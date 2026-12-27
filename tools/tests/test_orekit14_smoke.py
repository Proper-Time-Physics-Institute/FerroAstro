# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Pins of the orekit14 smoke corpus (OREKIT-PORT-PLAN.md O0, ORK-004).

The corpus is generated in the port oracle image ``ci/oracles/orekit14`` from the pinned USNO
leap-second and EOP files. These tests pin its data rows by SHA-256 (ORK-004: "data rows SHALL be
pinned by SHA-256"), check that its provenance header names exactly the pinned inputs, and check
its shape and internal consistency, so a corpus produced from other data or by a changed runner
cannot be committed unnoticed. No physical value is asserted here (AGENTS.md rule 1): the
corpus is a parity record of what Orekit returns, not a physics oracle. The corpus is regenerated
in the image by ``tools/oracles/run_oracles.sh orekit14`` (run by hand or by the manual
``oracles`` workflow, whose ``check`` job compares the data rows with this file).

The consistency checks look redundant next to the pin while the pin is unchanged, and they are:
they matter when the pin is legitimately moved. A regenerated corpus (new inputs, a new Orekit, a
changed runner) comes with a new pin computed from the new file, and the pin then proves nothing
about the new values; the exact UT1 identity, the unit quaternion and the matrix and point checks
still test that the regenerated rows agree with each other.

The data-row pin is a Python constant, not a ``tests/vectors`` row, so the ratchet does not watch
it; that is an O0 choice recorded in ORK-004's notes (port-crate corpora are pinned in vectors).
"""

from __future__ import annotations

import hashlib
import math
import re
from pathlib import Path

import fetch_jpl

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "ci" / "corpus" / "orekit14" / "orekit14-smoke.csv"

# SHA-256 of the data rows' raw bytes (the column line and every row, each ending in b"\n"), as
# produced by two runs and a --no-cache rebuild of the image on 2026-12-24.
DATA_ROWS_SHA256 = "87c773648e23da94b4b46f67ee2c4618325c981f2d6cbf69bd88d9a0857d279c"

COLUMNS = b"quantity,value"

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

# The exact forms of Java's Double.toHexString for a finite double: normal "0x1.<frac>p<exp>"
# with exp in -1022..1023, subnormal "0x0.<frac>p-1022", zero "0x0.0p0", each optionally
# negative. <frac> is at most 13 hex digits with trailing zeros removed (a single "0" when the
# fraction is zero, normal numbers only); the exponent is decimal without leading zeros or a plus.
_FRAC = r"(?:0|[0-9a-f]{0,12}[1-9a-f])"
_SUBFRAC = r"[0-9a-f]{0,12}[1-9a-f]"
_EXP = r"(?:0|[1-9][0-9]{0,2}|10[01][0-9]|102[0-3]|-(?:[1-9][0-9]{0,2}|10[01][0-9]|102[0-2]))"
JAVA_HEX = re.compile(rf"-?0x(?:1\.{_FRAC}p{_EXP}|0\.{_SUBFRAC}p-1022|0\.0p0)")

# The GCRF point whose ITRF image the runner records, from the quantity names above.
POINT_X_M = 7.0e6  # lint: allow-literal(the runner's fixed input point, not a physical value)


def split() -> tuple[list[bytes], list[bytes]]:
    """Return the raw header lines and data lines (column line first), checking the layout."""
    raw = CORPUS.read_bytes()
    assert raw.endswith(b"\n")
    lines = raw[:-1].split(b"\n")
    start = lines.index(COLUMNS)
    header, data = lines[:start], lines[start:]
    assert header
    assert all(h.startswith(b"#") for h in header)
    assert not any(d.startswith(b"#") for d in data)
    return header, data


def rows() -> list[tuple[str, str]]:
    """Return the data rows as ordered (quantity, value text) pairs."""
    _, data = split()
    out = []
    for row in data[1:]:
        name, sep, value = row.decode("ascii").partition(",")
        assert sep, row
        out.append((name, value))
    return out


def hex_value(text: str) -> float:
    """Parse one value written by Java's Double.toHexString; reject any other spelling."""
    assert JAVA_HEX.fullmatch(text), text
    value = float.fromhex(text)
    assert math.isfinite(value), text
    return value


# Spellings Java's Double.toHexString never writes for a finite double; each must be refused.
NOT_JAVA_HEX = [
    "abc",  # float.fromhex accepts it (2748.0)
    "0.5",  # float.fromhex reads it as hex (0.3125)
    "1e5",
    "inf",
    "-inf",
    "nan",
    "",
    "0x1.8P1",  # upper-case exponent marker
    "0X1.8p1",
    "0x1.8p+1",  # Java writes no plus sign
    "0x1.8p01",  # nor a leading zero
    "0x1.8",  # no exponent
    "0x1p1",  # no fraction point
    "0x1.p1",
    "0x2.0p1",  # leading digit is 0 or 1
    "0x0.0p-1022",  # zero is written 0x0.0p0
    "0x0.8p-1021",  # a subnormal always has exponent -1022
    " 0x1.8p1",
    "0x1.8p1 ",
    "+0x1.8p1",
    "0x1.8p1\n",
    "0x1.80p1",  # Java drops trailing zeros
    "0x1.00p0",
    "0x0.80p-1022",
    "0x1.0p-1023",  # below the normal exponent range
    "0x1.0p1024",
    "0x1.0p-2000",
    "0x1.12345678901234p0",  # more than 13 fraction digits
    "0x0.12345678901234p-1022",  # a subnormal fraction of more than 13 digits
]

# Spellings Java does write; each must be accepted.
JAVA_HEX_SAMPLES = [
    "0x1.8p1",
    "-0x1.0p-3",
    "0x1.0p0",
    "0x0.0p0",
    "-0x0.0p0",
    "0x0.8p-1022",
    "0x0.0000000000001p-1022",
    "0x0.fffffffffffffp-1022",  # the largest subnormal, 13 fraction digits
    "0x1.0p-1022",
    "0x1.fffffffffffffp1023",
    "-0x1.296ac34a6d0bap5",
]


def values() -> dict[str, float]:
    """Return the numeric rows as quantity -> value."""
    return {name: hex_value(text) for name, text in rows() if name != "date_utc_iso"}


# Verifies: ORK-004
def test_smoke_data_rows_are_pinned() -> None:
    _, data = split()
    text = b"".join(line + b"\n" for line in data)
    assert hashlib.sha256(text).hexdigest() == DATA_ROWS_SHA256


# Verifies: ORK-004, ORK-005
def test_smoke_header_names_the_pinned_inputs() -> None:
    header = [h.decode("utf-8") for h in split()[0]]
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
def test_hex_validator_refuses_other_spellings() -> None:
    for text in NOT_JAVA_HEX:
        try:
            hex_value(text)
        except (AssertionError, ValueError):
            continue
        raise AssertionError(f"accepted {text!r}")
    for text in JAVA_HEX_SAMPLES:
        assert hex_value(text) == float.fromhex(text), text


# Verifies: ORK-004
def test_smoke_rows_are_consistent() -> None:
    assert [name for name, _ in rows()] == QUANTITIES
    assert dict(rows())["date_utc_iso"] == "2020-01-01T00:00:00.000"
    v = values()
    # UT1-TAI = (UTC-TAI) + (UT1-UTC) exactly in doubles: the time scales and the EOP agree.
    assert v["ut1_minus_tai_s"] == v["utc_minus_tai_s"] + v["eop_ut1_minus_utc_s"]
    q0, q1, q2, q3 = (v[f"gcrf_to_itrf_q{k}"] for k in range(4))
    m = [[v[f"gcrf_to_itrf_m{i}{j}"] for j in range(3)] for i in range(3)]
    # A unit quaternion, to two ulps of 1.
    assert abs(q0 * q0 + q1 * q1 + q2 * q2 + q3 * q3 - 1.0) <= 2 * math.ulp(1.0)
    # The matrix is the quaternion's rotation, transposed (the layout Rotation.getMatrix uses
    # here): m[i][j] = r[j][i] with r the matrix of (q0, q1, q2, q3), to two ulps of 1.
    r = [
        [2 * (q0 * q0 + q1 * q1) - 1, 2 * (q1 * q2 - q0 * q3), 2 * (q1 * q3 + q0 * q2)],
        [2 * (q1 * q2 + q0 * q3), 2 * (q0 * q0 + q2 * q2) - 1, 2 * (q2 * q3 - q0 * q1)],
        [2 * (q1 * q3 - q0 * q2), 2 * (q2 * q3 + q0 * q1), 2 * (q0 * q0 + q3 * q3) - 1],
    ]
    for i in range(3):
        for j in range(3):
            assert abs(m[i][j] - r[j][i]) <= 2 * math.ulp(1.0), (i, j)
    # The transformed point (x, 0, 0) is x times the matrix's first column, to a few ulps of x.
    for i, axis in enumerate("xyz"):
        p = v[f"itrf_of_gcrf_7e6_0_0_{axis}_m"]
        assert abs(p - POINT_X_M * m[i][0]) <= 4 * math.ulp(POINT_X_M), axis
