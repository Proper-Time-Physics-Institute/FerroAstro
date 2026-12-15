# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Generate the pyerfa 2.0.1.5 Earth-orientation goldens (REF-009, PHY-024..026, TST-003).

ADR-0018 section 2 ("Run both"). Two CSV files are written to ``tests/goldens/`` (the defaults):

``erfa-earth-pyerfa.csv``
    At 103 TT epochs (1800-2200 every 4 years, plus J2000.0 and the ``t_erfa_c.c`` epoch
    MJD 53736.0), each a two-part Julian date "0 h + fraction of day", with a UT1 date and
    polar-motion and celestial-pole-offset inputs chosen by this generator (see below):
    ``nut06a`` (dpsi, deps), ``xys06a`` (X, Y, s), ``c2i06a`` and ``pnm06a`` matrices, ``eo06a``,
    ``era00``, ``gmst06``, ``gst06a``, ``ee06a``, ``sp00``, ``pom00`` and ``c2t06a`` matrices, and
    the ``c2ixys`` matrix with the offsets applied (X + dX, Y + dY, s from ``s06`` at X, Y).
``erfa-ut1-pyerfa.csv``
    ``utcut1`` at UTC instants from 1972 to the last leap second in pyerfa's built-in table
    (2017-01-01): 0 h and a fraction of every January 15 and July 15, and, for every leap second,
    fd = 86399/86400 of the leap-second day and 0 h of the next day, each with a synthetic
    UT1 - UTC.

**Synthetic EOP, no IERS data.** xp, yp, dX, dY, TT - UT1 and UT1 - UTC are deterministic
functions of the row index written in this file (``synthetic_eop``). Their magnitudes are of the
order of the real ones only so that every term of the chain is exercised; they are not Earth
orientation values and must never be used as such (ADR-0018 section 2; LIC-003, DEP-017).

Every float is written with ``repr`` (shortest round-trip form). The header records the
generator, pyerfa/ERFA/SOFA/numpy versions, the git commit of this script and the UTC generation
time. Consumers pin the file SHA-256 in the vectors that cite it.

Usage::

    uv run --group goldens python goldens/erfa_earth.py [--out-dir DIR]
"""

from __future__ import annotations

import argparse
import math
import os
import platform
import subprocess
from collections.abc import Iterator, Sequence
from datetime import UTC, datetime
from pathlib import Path
from typing import Any, NamedTuple

import erfa
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
PYERFA_PIN = "2.0.1.5"
FIRST_YEAR, LAST_YEAR, STEP_YEARS = 1800, 2200, 4
GOLDEN_RATIO_FRAC = (math.sqrt(5.0) - 1.0) / 2.0
J2000_JD = 2451545.0
MJD_ZERO = 2400000.5
T_ERFA_C_MJD = 53736.0  # the date most t_erfa_c.c Earth-orientation tests use
LAST_LEAP = (2017, 1)  # last leap second in pyerfa 2.0.1.5's built-in table; checked at run time
FIRST_UTC_YEAR = 1972
SECONDS_PER_DAY = 86400.0

# Synthetic EOP amplitudes (generator choices, not IERS values): polar motion 0.3 arcsec,
# celestial pole offsets 0.3 mas, |UT1 - UTC| < 0.9 s, TT - UT1 between 30 s and 90 s.
XP_YP_AMPLITUDE_ARCSEC = 0.3
DX_DY_AMPLITUDE_ARCSEC = 0.3e-3
DUT1_AMPLITUDE_S = 0.9
TT_UT1_MID_S, TT_UT1_HALF_RANGE_S = 60.0, 30.0

MATRIX = tuple(f"{i}{j}" for i in (1, 2, 3) for j in (1, 2, 3))
EARTH_COLUMNS = [
    "k",
    "tt1",
    "tt2",
    "ut1_1",
    "ut1_2",
    "xp",
    "yp",
    "dx",
    "dy",
    "nut06a_dpsi",
    "nut06a_deps",
    "xys06a_x",
    "xys06a_y",
    "xys06a_s",
    *(f"c2i06a_{e}" for e in MATRIX),
    *(f"pnm06a_{e}" for e in MATRIX),
    "eo06a",
    "era00",
    "gmst06",
    "gst06a",
    "ee06a",
    "sp00",
    *(f"pom00_{e}" for e in MATRIX),
    *(f"c2t06a_{e}" for e in MATRIX),
    *(f"c2ixys_dxdy_{e}" for e in MATRIX),
]
UT1_COLUMNS = ["k", "utc1", "utc2", "dut1", "ut1_1", "ut1_2"]


class SyntheticEop(NamedTuple):
    """Generator-chosen EOP inputs for one row (radians and seconds); never IERS data."""

    xp: float
    yp: float
    dx: float
    dy: float
    tt_minus_ut1_s: float
    dut1_s: float


def synthetic_eop(k: int) -> SyntheticEop:
    """Deterministic synthetic EOP for row ``k``: sweeps of the golden-ratio sequence."""
    phase = 2.0 * math.pi * math.fmod((k + 1) * GOLDEN_RATIO_FRAC, 1.0)
    pm = XP_YP_AMPLITUDE_ARCSEC * erfa.DAS2R
    cpo = DX_DY_AMPLITUDE_ARCSEC * erfa.DAS2R
    return SyntheticEop(
        xp=pm * math.cos(phase),
        yp=pm * math.sin(phase),
        dx=cpo * math.sin(2.0 * phase),
        dy=cpo * math.cos(3.0 * phase),
        tt_minus_ut1_s=TT_UT1_MID_S + TT_UT1_HALF_RANGE_S * math.sin(phase),
        dut1_s=DUT1_AMPLITUDE_S * math.sin(phase + 1.0),
    )


def git_head() -> str:
    """Return ``<sha>`` of HEAD, with ``-dirty`` if this script has uncommitted changes.

    Inside the ERFA oracle image there is no git checkout: the runner passes the commit in
    ``FA_GENERATOR_SHA`` (the header line changes, the data rows do not).
    """
    if env := os.environ.get("FA_GENERATOR_SHA", "").strip():
        return env
    sha = subprocess.run(  # noqa: S603
        ["git", "-C", str(ROOT), "rev-parse", "HEAD"],  # noqa: S607
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    status = subprocess.run(  # noqa: S603
        ["git", "-C", str(ROOT), "status", "--porcelain", "--", str(Path(__file__))],  # noqa: S607
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    return f"{sha}-dirty" if status else sha


def scalar(x: Any) -> float:  # noqa: ANN401 - pyerfa returns numpy scalars or 0-d arrays
    """Convert a pyerfa result to a Python float, exactly."""
    return float(np.asarray(x, dtype=np.float64))


def flat(m: Any) -> list[float]:  # noqa: ANN401 - numpy 3x3 array
    """Row-major elements of a 3x3 matrix."""
    return [float(x) for x in np.asarray(m, dtype=np.float64).reshape(9)]


def epochs() -> Iterator[tuple[int, float, float]]:
    """Yield ``(k, tt1, tt2)`` for the golden TT epochs."""
    k = 0
    for year in range(FIRST_YEAR, LAST_YEAR + 1, STEP_YEARS):
        month = 1 + (5 * k) % 12
        day = 1 + (13 * k) % 28
        djm0, djm = erfa.cal2jd(year, month, day)
        yield k, scalar(djm0) + scalar(djm), math.fmod((k + 1) * GOLDEN_RATIO_FRAC, 1.0)
        k += 1
    yield k, J2000_JD, 0.0
    yield k + 1, MJD_ZERO + T_ERFA_C_MJD, 0.0


def earth_rows() -> Iterator[list[str]]:
    """Compute one golden row per TT epoch."""
    for k, tt1, tt2 in epochs():
        eop = synthetic_eop(k)
        ut1_1, ut1_2 = tt1, tt2 - eop.tt_minus_ut1_s / SECONDS_PER_DAY
        dpsi, deps = (scalar(v) for v in erfa.nut06a(tt1, tt2))
        x, y, s = (scalar(v) for v in erfa.xys06a(tt1, tt2))
        sp = scalar(erfa.sp00(tt1, tt2))
        xo, yo = x + eop.dx, y + eop.dy
        values: list[object] = [k, tt1, tt2, ut1_1, ut1_2, eop.xp, eop.yp, eop.dx, eop.dy]
        values += [dpsi, deps, x, y, s]
        values += flat(erfa.c2i06a(tt1, tt2)) + flat(erfa.pnm06a(tt1, tt2))
        values += [
            scalar(erfa.eo06a(tt1, tt2)),
            scalar(erfa.era00(ut1_1, ut1_2)),
            scalar(erfa.gmst06(ut1_1, ut1_2, tt1, tt2)),
            scalar(erfa.gst06a(ut1_1, ut1_2, tt1, tt2)),
            scalar(erfa.ee06a(tt1, tt2)),
            sp,
        ]
        values += flat(erfa.pom00(eop.xp, eop.yp, sp))
        values += flat(erfa.c2t06a(tt1, tt2, ut1_1, ut1_2, eop.xp, eop.yp))
        values += flat(erfa.c2ixys(xo, yo, scalar(erfa.s06(tt1, tt2, x, y))))
        yield [repr(v) if isinstance(v, float) else str(v) for v in values]


def last_leap() -> tuple[int, int]:
    """(year, month) of the last entry of pyerfa's built-in leap-second table."""
    table = erfa.leap_seconds.get()
    return int(table[-1]["year"]), int(table[-1]["month"])


def utc_instants() -> Iterator[tuple[float, float]]:
    """Two-part UTC Julian dates, 1972 to the last leap second (``utcut1`` arguments)."""
    if last_leap() != LAST_LEAP:
        msg = f"pyerfa leap-second table ends at {last_leap()}, expected {LAST_LEAP}"
        raise SystemExit(msg)
    last_second = (SECONDS_PER_DAY - 1.0) / SECONDS_PER_DAY
    leaps = [(int(r["year"]), int(r["month"])) for r in erfa.leap_seconds.get()]
    for year in range(FIRST_UTC_YEAR, LAST_LEAP[0] + 1):
        for month in (1, 7):
            djm0, djm = erfa.cal2jd(year, month, 15)
            jd = scalar(djm0) + scalar(djm)
            yield jd, 0.0
            yield jd, math.fmod(year * GOLDEN_RATIO_FRAC, 1.0)
            if (year, month) in leaps and (year, month) > (FIRST_UTC_YEAR, 1):
                b0, b1 = erfa.cal2jd(year, month, 1)
                boundary = scalar(b0) + scalar(b1)
                # fd = 86399/86400 of the previous UTC day, then 0 h after. That day is 86401 s
                # long and ERFA's quasi-JD UTC scales fd by the day's length, so the first instant
                # falls inside the leap second (about 23:59:60.00001); a port must follow ERFA's
                # convention there (eraUtcut1 note 2, as quoted in the pyerfa docstring).
                yield boundary - 1.0, last_second
                yield boundary, 0.0


def ut1_rows() -> Iterator[list[str]]:
    """``utcut1`` for each UTC instant with a synthetic UT1 - UTC."""
    for k, (utc1, utc2) in enumerate(utc_instants()):
        dut1 = synthetic_eop(k).dut1_s
        u1, u2 = (scalar(v) for v in erfa.utcut1(utc1, utc2, dut1))
        values: list[object] = [k, utc1, utc2, dut1, u1, u2]
        yield [repr(v) if isinstance(v, float) else str(v) for v in values]


def header(title: str, units: str, columns: Sequence[str], n: int) -> str:
    """Provenance header lines (``#``-prefixed) and the column line."""
    if erfa.__version__ != PYERFA_PIN:
        msg = f"pyerfa {erfa.__version__} != pinned {PYERFA_PIN} (REF-009)"
        raise SystemExit(msg)
    # REUSE-IgnoreStart (header text written into the CSV, not this file's licence)
    lines = [
        "SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute",
        "SPDX-License-Identifier: Apache-2.0",
        # REUSE-IgnoreEnd
        title,
        f"generated_by: tools/goldens/erfa_earth.py@{git_head()}",
        f"engine: pyerfa {erfa.__version__} (ERFA {erfa.version.erfa_version}, "
        f"SOFA {erfa.version.sofa_version}), numpy {np.__version__}, "
        f"Python {platform.python_version()} on {platform.machine()}",
        f"generated_utc: {datetime.now(UTC).strftime('%Y-%m-%dT%H:%M:%SZ')}",
        f"rows: {n}",
        f"units: {units}",
        "EOP inputs (xp, yp, dx, dy, UT1, dut1) are SYNTHETIC, chosen by the generator; "
        "no IERS data (ADR-0018)",
    ]
    return "".join(f"# {line}\n" for line in lines) + ",".join(columns) + "\n"


def write(
    path: Path, title: str, units: str, columns: Sequence[str], body: list[list[str]]
) -> None:
    """Write one CSV file."""
    text = header(title, units, columns, len(body))
    path.write_text(text + "".join(",".join(r) + "\n" for r in body), encoding="utf-8")
    print(f"wrote {path} ({len(body)} rows)")


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out-dir", type=Path, default=ROOT / "tests" / "goldens")
    args = parser.parse_args(argv)
    args.out_dir.mkdir(parents=True, exist_ok=True)
    write(
        args.out_dir / "erfa-earth-pyerfa.csv",
        "pyerfa IAU 2006/2000A Earth-orientation goldens: nut06a, xys06a, c2i06a, pnm06a, eo06a, "
        "era00, gmst06, gst06a, ee06a, sp00, pom00, c2t06a, c2ixys with dX, dY, 1800-2200 "
        "(REF-009, ADR-0018)",
        "tt1, tt2, ut1_1, ut1_2: two-part Julian dates in days; angles, xp, yp, dx, dy, X, Y, s "
        "in radians; matrices dimensionless",
        EARTH_COLUMNS,
        list(earth_rows()),
    )
    write(
        args.out_dir / "erfa-ut1-pyerfa.csv",
        "pyerfa utcut1 with synthetic UT1 - UTC, 1972 to the last leap second (REF-009, PHY-025)",
        "utc1, utc2, ut1_1, ut1_2: two-part Julian dates in days (ERFA quasi-JD UTC); dut1 s",
        UT1_COLUMNS,
        list(ut1_rows()),
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
