# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Pins of the orekit14 smoke corpus (OREKIT-PORT-PLAN.md O0, ORK-004).

The corpus is generated in the port oracle image ``ci/oracles/orekit14`` from the pinned USNO
leap-second and EOP files. These tests pin its data rows by SHA-256 (ORK-004: "data rows SHALL be
pinned by SHA-256"), check that its provenance header names exactly the pinned inputs, and check
its shape and internal consistency, so a corpus produced from other data or by a changed runner
cannot be committed unnoticed. No physical value is asserted here (AGENTS.md rule 1): the
corpus is a parity record of what Orekit returns, not a physics oracle. Regenerating the corpus
in the image is the manual ``oracles`` workflow's job (O0, next PR).
"""

from __future__ import annotations

import hashlib
from pathlib import Path

import fetch_jpl

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "ci" / "corpus" / "orekit14" / "orekit14-smoke.csv"

# SHA-256 of the data rows (every line not starting with '#', each ending in '\n'), as produced by
# two runs and a --no-cache rebuild of the image on 2026-12-24.
DATA_ROWS_SHA256 = "87c773648e23da94b4b46f67ee2c4618325c981f2d6cbf69bd88d9a0857d279c"

QUANTITIES = [
    "date_utc_iso",
    "utc_minus_tai_s",
    "tt_minus_tai_s",
    "ut1_minus_tai_s",
    "eop_ut1_minus_utc_s",
    "pole_xp_rad",
    "pole_yp_rad",
    "nro_dx_rad",
    "nro_dy_rad",
    "gcrf_to_itrf_q0",
    "gcrf_to_itrf_q1",
    "gcrf_to_itrf_q2",
    "gcrf_to_itrf_q3",
    *[f"gcrf_to_itrf_m{i}{j}" for i in range(3) for j in range(3)],
    "itrf_of_gcrf_7e6_0_0_x_m",
    "itrf_of_gcrf_7e6_0_0_y_m",
    "itrf_of_gcrf_7e6_0_0_z_m",
]


def split() -> tuple[list[str], list[str]]:
    """Return the corpus's header lines and data lines."""
    lines = CORPUS.read_text(encoding="utf-8").splitlines()
    return [x for x in lines if x.startswith("#")], [x for x in lines if not x.startswith("#")]


def values() -> dict[str, str]:
    """Return the data rows as quantity -> value text."""
    _, data = split()
    assert data[0] == "quantity,value"
    return dict(row.split(",", 1) for row in data[1:])


# Verifies: ORK-004
def test_smoke_data_rows_are_pinned() -> None:
    _, data = split()
    text = "".join(line + "\n" for line in data)
    assert hashlib.sha256(text.encode("utf-8")).hexdigest() == DATA_ROWS_SHA256


# Verifies: ORK-004, ORK-005
def test_smoke_header_names_the_pinned_inputs() -> None:
    header, _ = split()
    manifest = fetch_jpl.load_manifest()
    expected = [
        f"# input: {manifest['usno-tai-utc'].file} sha256 {manifest['usno-tai-utc'].sha256}",
        f"# input: {manifest['usno-finals2000a-all'].file} "
        f"sha256 {manifest['usno-finals2000a-all'].sha256}",
    ]
    assert [h for h in header if h.startswith("# input:")] == expected
    assert "# family: smoke" in header
    assert any(h.startswith("# orekit: 14.0 commit 884e7fdd") for h in header)
    assert any(h.startswith("# hipparchus: 5.0 commit 3d745320") for h in header)
    assert not any(h.endswith("unset") or h.endswith("-dirty") for h in header)


# Verifies: ORK-004
def test_smoke_rows_are_consistent() -> None:
    v = values()
    assert list(v) == QUANTITIES
    assert v["date_utc_iso"] == "2020-01-01T00:00:00.000"
    for name in QUANTITIES[1:]:
        float.fromhex(v[name])  # every value is hex-float text
    # (UT1-TAI) - (UTC-TAI) is the EOP's UT1-UTC: the time scales and the EOP agree.
    ut1_tai = float.fromhex(v["ut1_minus_tai_s"])
    utc_tai = float.fromhex(v["utc_minus_tai_s"])
    ut1_utc = float.fromhex(v["eop_ut1_minus_utc_s"])
    # The bounds below are float rounding, not physical tolerances.
    assert abs((ut1_tai - utc_tai) - ut1_utc) < 1e-12  # lint: allow-literal(double rounding)
    # The rotation is a unit quaternion.
    q = [float.fromhex(v[f"gcrf_to_itrf_q{k}"]) for k in range(4)]
    assert abs(sum(x * x for x in q) - 1.0) < 1e-15  # lint: allow-literal(double rounding)
