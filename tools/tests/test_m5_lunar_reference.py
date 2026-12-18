# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/m5_lunar_reference.py and of the M5 lunar/tidal vector file (ADR-0019).

The synthetic tests use structural fixtures only (no physics value). The data tests read the
pinned JPL/NAIF products from the cache: they skip with a message when a product is absent and
fail instead when ``FA_REQUIRE_DATA=1`` (docs/standards/testing.md item 9). A cached file that
does not match its pin is always an error.
"""

from __future__ import annotations

import json
import os
import tomllib
from collections.abc import Iterable
from pathlib import Path

import jsonschema
import numpy as np
import pytest
from numpy.polynomial import chebyshev

import m5_lunar_reference as m5

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = ROOT / "tests" / "vectors" / "schema.json"
EPS = float(np.finfo(np.float64).eps)
PHY_IDS = ("PHY-028", "PHY-029", "PHY-030", "PHY-031", "PHY-032")
#: Structural counts of PR #90 (not physical values): vectors in the file, Folkner mapping rows,
#: PHY-031 header names, and the points each libration check covers with the pinned products
#: (testpo.440 target-15 points inside the three ASCII centuries, all of them, and the 2-day grid).
N_VECTORS, N_MAPPING_ROWS, N_PHY031_NAMES = 109, 78, 80
LIBRATION_POINTS = {
    "PHY032-LIBR-ASCII-TESTPO-MAX-DEL": 254,
    "PHY032-LIBR-PCK-TESTPO-MAX-DEL": 930,
    "PHY032-LIBR-PCK-ASCII-ANGLE-MAX-DEL": 54_832,  # lint: allow-literal(structural point count)
    "PHY032-LIBR-PCK-ASCII-RATE-MAX-DEL": 54_832,  # lint: allow-literal(structural point count)
}


def _paths(names: Iterable[str]) -> dict[str, Path]:
    """Locate products; skip when absent unless FA_REQUIRE_DATA=1 (testing.md item 9)."""
    try:
        return m5.product_paths(names)
    except m5.DataMissingError as e:
        msg = f"skipped: {e}; FA_REQUIRE_DATA=1 makes this fail"
        if os.environ.get("FA_REQUIRE_DATA") == "1":
            pytest.fail(msg.replace("skipped: ", "required data missing: "))
        pytest.skip(msg)


# Verifies: PHY-028, PHY-029, PHY-030, PHY-031, PHY-032
def test_vector_file_validates_and_covers_every_m5_requirement() -> None:
    doc = tomllib.loads(m5.VECTORS.read_text(encoding="utf-8"))
    jsonschema.validate(doc, json.loads(SCHEMA.read_text(encoding="utf-8")))
    ids = [v["id"] for v in doc["vector"]]
    assert len(ids) == N_VECTORS
    assert len(ids) == len(set(ids))
    covered = {r for v in doc["vector"] for r in v["requirement"]}
    assert set(PHY_IDS) <= covered


# Verifies: PHY-031
def test_every_folkner_mapping_row_names_a_phy031_header_name() -> None:
    vectors = m5.load_vectors()
    rows = [v for k, v in vectors.items() if k.startswith(m5.HDR430_PREFIX)]
    assert len(rows) == N_MAPPING_ROWS
    assert len(m5.PHY031_NAMES) == len(set(m5.PHY031_NAMES)) == N_PHY031_NAMES
    for row in rows:
        name = row["id"].removeprefix(m5.HDR430_PREFIX)
        assert name in m5.PHY031_NAMES, name
        assert set(row["tolerance"]) == {"abs"}
        assert isinstance(row["value"], str), "printed digits are kept as a decimal string"
    # Only the disputed TAUE1 (OI-86) and J4E (OI-91) are non-gating.
    blocked = {
        r["id"].removeprefix(m5.HDR430_PREFIX): r["blocked_by"] for r in rows if "blocked_by" in r
    }
    assert blocked == {"TAUE1": "OI-86", "J4E": "OI-91"}


# Verifies: PHY-032
def test_chebyshev_reader_matches_numpy_on_synthetic_blocks() -> None:
    rng = np.random.default_rng(seed=1)
    nrec, nsub, ncomp, ncoef = 3, 4, 3, 10
    span = float(2**5)  # structural: record length of the synthetic blocks
    t0 = np.arange(nrec, dtype=np.float64) * span
    blocks = m5.ChebBlocks(t0, t0 + span, rng.standard_normal((nrec, nsub, ncomp, ncoef)))
    jd = blocks.grid()
    values, rates = blocks.evaluate(jd)
    sub_len = span / nsub
    for i, t in enumerate(jd):
        rec = int(t // span)
        sub = min(int((t - t0[rec]) // sub_len), nsub - 1)
        x = 2.0 * (t - t0[rec] - sub * sub_len) / sub_len - 1.0
        for c in range(ncomp):
            coef = blocks.coef[rec, sub, c]
            want = chebyshev.chebval(x, coef)
            dwant = chebyshev.chebval(x, chebyshev.chebder(coef)) * 2.0 / sub_len
            scale = float(np.abs(coef).sum())
            assert abs(values[i, c] - want) <= 64 * EPS * scale
            assert abs(rates[i, c] - dwant) <= 64 * EPS * scale * ncoef**2
    with pytest.raises(ValueError, match="outside"):
        blocks.evaluate(np.array([t0[0] - 1.0]))


# Verifies: PHY-032
def test_ascii_record_layout_and_group1050_pointer() -> None:
    # Toy header with two items: item 0 (start 3, 2 coefficients, 1 sub-interval, 1 component
    # read as 1) and item 1 (start 5, 2 coefficients, 2 sub-intervals, read with 1 component).
    header = "GROUP   1050\n  3  5\n  2  2\n  1  2\n\nGROUP   1070\n"
    coeffs = ["1", "2", "3", "4", "5", "6"]
    rec = ["0.0D+00", "0.32D+02", *[f"0.{c}D+01" for c in coeffs]]
    text = "     1   8\n" + "\n".join("  ".join(rec[i : i + 3]) for i in range(0, len(rec), 3))
    assert m5.group1050(header) == [(3, 2, 1), (5, 2, 2)]
    blocks = m5.read_ascii_item(header, [text], item=1, ncomp=1)
    assert blocks.coef.shape == (1, 2, 1, 2)
    assert blocks.coef[0, :, 0, :].ravel().tolist() == [float(c) for c in coeffs[2:6]]


# Verifies: PHY-032
def test_testeph_del_scales_only_psi() -> None:
    jdepoc = 0.0
    years = 2
    t = jdepoc + years * m5.DAYS_PER_YEAR
    psi = m5.TestPoint(t, m5.LIBRATION_TARGET, 0, m5.PSI_COORD, 1.0)
    phi = m5.TestPoint(t, m5.LIBRATION_TARGET, 0, 1, 1.0)
    assert m5.testeph_del(psi, 0.0, jdepoc) == 1.0 / (1.0 + m5.PSI_SCALE_PER_YEAR * years)
    assert m5.testeph_del(phi, 0.0, jdepoc) == 1.0
    two_pi = 2.0 * np.pi
    assert np.allclose(m5.wrap_pi(np.array([two_pi, -two_pi, 0.5])), [0.0, 0.0, 0.5])


# Verifies: PHY-032
def test_max_testpo_wrap_removes_whole_turns_of_angles_only() -> None:
    # Structural fixture: an angle stored one turn away (as a PCK may store psi) and a rate.
    two_pi = 2.0 * np.pi
    jdepoc = 0.0
    angle, psi, rate = 0.25, 0.5, 0.25
    points = [
        m5.TestPoint(jdepoc, m5.LIBRATION_TARGET, 0, 1, angle),
        m5.TestPoint(jdepoc, m5.LIBRATION_TARGET, 0, m5.PSI_COORD, psi),
        m5.TestPoint(jdepoc, m5.LIBRATION_TARGET, 0, 4, rate),
    ]
    values = np.array([[angle + two_pi, 0.0, 0.0], [0.0, 0.0, psi - two_pi], [0.0, 0.0, 0.0]])
    rates = np.array([[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [rate, 0.0, 0.0]])
    d, _ = m5._max_testpo(points, values, rates, jdepoc, wrap=True)
    assert d <= 8 * EPS * two_pi
    d, _ = m5._max_testpo(points, values, rates, jdepoc, wrap=False)
    assert d == pytest.approx(two_pi)
    # A rate is never wrapped: a whole turn there stays a full difference.
    rates[2, 0] += two_pi
    d, where = m5._max_testpo(points, values, rates, jdepoc, wrap=True)
    assert d == pytest.approx(two_pi)
    assert where.endswith("coord 4")


# Verifies: PHY-031
def test_decimal_mapping_check_is_exact() -> None:
    header = (
        "GROUP   1040\n   2\n  AA  BB\n\nGROUP   1041\n   2\n"
        "  0.123456789012345678D-02  -0.25D+00\n\nGROUP   1050\n"
    )
    tol = 0.5 * 10.0**-20  # structural: half a unit in the 20th decimal of the toy token
    vectors = {
        f"{m5.HDR430_PREFIX}AA": {"value": "0.00123456789012345678", "tolerance": {"abs": tol}},
        f"{m5.HDR430_PREFIX}BB": {
            "value": "-0.2500000000000000001",
            "tolerance": {"abs": tol},
            "blocked_by": "OI-1",
        },
    }
    checks = {c.vector_id: c for c in m5.de430_mapping_checks(header, vectors)}
    assert checks[f"{m5.HDR430_PREFIX}AA"].passed
    bb = checks[f"{m5.HDR430_PREFIX}BB"]
    assert not bb.passed
    assert not bb.gating


# Verifies: PHY-031
def test_header440_has_every_phy031_name() -> None:
    paths = _paths(("de440-header",))
    check, missing = m5.header_name_checks(
        paths["de440-header"].read_text(encoding="utf-8"), m5.load_vectors()
    )
    assert check.passed, f"names absent from header.440: {missing}"


# Verifies: PHY-031
def test_folkner_2014_tables_against_de430_header() -> None:
    paths = _paths(("de430-header",))
    checks = m5.de430_mapping_checks(
        paths["de430-header"].read_text(encoding="utf-8"), m5.load_vectors()
    )
    for c in checks:
        print(c.line())
    assert len(checks) == N_MAPPING_ROWS
    assert all(c.points == 1 for c in checks)
    failed = [c.vector_id for c in checks if c.gating and not c.passed]
    assert not failed, failed


# Verifies: PHY-032, REF-001, REF-004
def test_libration_oracles_against_testpo_and_each_other() -> None:
    paths = _paths(m5.LIBRATION_PRODUCTS)
    checks = m5.libration_checks(paths, m5.load_vectors())
    for c in checks:
        print(c.line())
    assert {c.vector_id: c.points for c in checks} == LIBRATION_POINTS
    failed = [c.line() for c in checks if not c.passed]
    assert not failed, failed
