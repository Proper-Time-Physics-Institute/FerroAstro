# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Reference checks for M5's lunar and tidal vectors that pinned data can settle today (ADR-0019).

The bounds live in ``tests/vectors/m5-lunar-tides.toml``, which was committed before this script
was first run. The script evaluates, from the JPL and NAIF products pinned in
``tests/data/MANIFEST.toml`` (fetched by ``fetch_jpl.py``, never committed):

``libration`` (PHY-032 acceptance 1)
    the DE440 libration item (``header.440`` GROUP 1050, 13th item, three Euler angles) read from
    the ASCII Chebyshev blocks ``ascp01550/01950/02550.440`` by an independent reader in this
    file, and the NAIF lunar binary PCK ``moon_pa_de440_200625.bpc`` read by jplephem 2.24
    (REF-004), each against ``testpo.440``'s target-15 points with testeph.f's DEL, and against
    each other on a 2-day grid;
``de430-map`` (PHY-031 acceptance 5)
    Folkner et al. 2014's printed DE430 values (the ``FOLKNER14-HDR430-<NAME>`` vectors) against
    the tokens of ``header.430_229``, compared as exact decimals;
``header-names`` (PHY-031 acceptance 1)
    the header names the M5 model will read, against GROUP 1040 of ``header.440`` (and, for
    information, of ``header.430_229``).

It prints maxima, differences and pass/fail against the vectors, never a header value, and exits
1 when a gating vector fails (rows with ``blocked_by`` are reported only). It shares no code with
FerroAstro's Rust readers. Usage::

    uv run python m5_lunar_reference.py all [--data-dir DIR]
"""

from __future__ import annotations

import argparse
import math
import sys
import tomllib
from collections.abc import Iterable, Sequence
from dataclasses import dataclass
from decimal import Decimal
from pathlib import Path
from typing import Any

import numpy as np
from numpy.typing import NDArray

import fetch_jpl
from oracles.header440 import Header440

ROOT = Path(__file__).resolve().parent.parent
VECTORS = ROOT / "tests" / "vectors" / "m5-lunar-tides.toml"

#: testeph.f target code of the lunar librations and the coordinate index of psi (lines 191-200).
LIBRATION_TARGET = 15
PSI_COORD = 3
#: testeph.f lines 198-200: DEL for psi is divided by ``1 + 100 |t - JDEPOC| / 365.25``.
PSI_SCALE_PER_YEAR = 100.0
DAYS_PER_YEAR = 365.25
#: 0-based column of the lunar librations in GROUP 1050 (testeph.f ``IPT(.,13)``, 3 components).
LIBRATION_ITEM = 12
LIBRATION_COMPONENTS = 3
SECONDS_PER_DAY = 86400.0
#: PHY032-LIBR-PCK-ASCII-*: samples at record start + 2k days, k = 0 .. 15.
GRID_STEP_DAYS = 2.0
GRID_PER_RECORD = 16
#: NAIF body id of the Moon's principal-axes orientation in the PCK.
PCK_BODY = 31008

ASCII_PRODUCTS = ("de440-ascp01550", "de440-ascp01950", "de440-ascp02550")
LIBRATION_PRODUCTS = ("de440-header", "de440-testpo", *ASCII_PRODUCTS, "naif-moon-pa-de440-bpc")
HDR430_PREFIX = "FOLKNER14-HDR430-"

#: PHY-031 acceptance (1): the header names the M5 model reads. The lunar degree-2 names C21M,
#: S21M, S22M and C22M are left out (OI-88 (c)).
PHY031_NAMES: tuple[str, ...] = (
    *("PHI", "THT", "PSI", "OMEGAX", "OMEGAY", "OMEGAZ"),
    *("OMGCX", "OMGCY", "OMGCZ", "PHIC", "THTC", "PSIC"),
    *("RE", "J2E", "J3E", "J4E", "J5E", "J2EDOT", "J2ET2"),
    *("K2E0", "K2E1", "K2E2", "TAUE0", "TAUE1", "TAUE2", "TAUER1", "TAUER2"),
    *("ROTEX", "ROTEY", "DROTEX", "DROTEY"),
    *("AM", "K2M", "TAUM", "LBET", "LGAM", "IFAC", "COBLAT", "KVC"),
    *(f"J{n}M" for n in range(2, 7)),
    *(f"{cs}{n}{m}M" for cs in "CS" for n in range(3, 7) for m in range(1, n + 1)),
)

FloatArray = NDArray[np.float64]


class DataMissingError(Exception):
    """A pinned product is not in the cache."""


# ---------------------------------------------------------------------------------------------
# Vectors and data products
# ---------------------------------------------------------------------------------------------


def load_vectors(path: Path = VECTORS) -> dict[str, dict[str, Any]]:
    """Return the vectors of ``path`` by id."""
    doc = tomllib.loads(path.read_text(encoding="utf-8"))
    return {v["id"]: v for v in doc["vector"]}


def bound(row: dict[str, Any]) -> float:
    """Return the allowed deviation of a row (``max(abs, rel |value|)``, as ferroastro-vectors)."""
    tol = row["tolerance"]
    value = abs(float(row["value"]))
    return max(float(tol.get("abs", 0.0)), float(tol.get("rel", 0.0)) * value)


def product_paths(names: Iterable[str], directory: Path | None = None) -> dict[str, Path]:
    """Locate pinned products in the cache, re-verifying each SHA-256 pin.

    Raises
    ------
    DataMissingError
        if a product is absent (callers skip or fail per ``FA_REQUIRE_DATA``).
    fetch_jpl.FetchError
        if a cached file does not match its pin (always an error, never a skip).
    """
    manifest = fetch_jpl.load_manifest()
    where = directory if directory is not None else fetch_jpl.data_dir()
    out: dict[str, Path] = {}
    for name in names:
        p = manifest[name]
        status = fetch_jpl.verify(p, where)
        if status == "MISSING":
            msg = f"{p.file} not cached at {where} (run tools/fetch_jpl.py {name})"
            raise DataMissingError(msg)
        if status != "ok":
            msg = f"{where / p.file} does not match its pinned SHA-256 (MANIFEST {name})"
            raise fetch_jpl.FetchError(msg)
        out[name] = where / p.file
    return out


# ---------------------------------------------------------------------------------------------
# DE ASCII Chebyshev reader (independent of FerroAstro)
# ---------------------------------------------------------------------------------------------


def fortran_float(token: str) -> float:
    """Parse a Fortran ``D``-exponent real."""
    return float(token.replace("D", "E").replace("d", "e"))


def group_tokens(text: str, group: str) -> list[str]:
    """Tokens between ``GROUP <group>`` and the next ``GROUP`` line of a JPL ASCII header."""
    tokens = text.split()
    for i in range(len(tokens) - 1):
        if tokens[i] == "GROUP" and tokens[i + 1] == group:
            rest = tokens[i + 2 :]
            end = next((k for k, t in enumerate(rest) if t == "GROUP"), len(rest))
            return rest[:end]
    msg = f"GROUP {group} missing"
    raise ValueError(msg)


def group1050(text: str) -> list[tuple[int, int, int]]:
    """GROUP 1050 as ``(start, ncoeff, nsub)`` per item (1-based start into a record)."""
    nums = [int(t) for t in group_tokens(text, "1050")]
    if len(nums) % 3:
        msg = f"GROUP 1050 has {len(nums)} entries, not three rows"
        raise ValueError(msg)
    n = len(nums) // 3
    return [(nums[j], nums[n + j], nums[2 * n + j]) for j in range(n)]


def header_tokens(text: str) -> dict[str, str]:
    """GROUP 1040 names mapped to their raw GROUP 1041 tokens (no conversion)."""
    names = group_tokens(text, "1040")
    values = group_tokens(text, "1041")
    n = int(names[0])
    if int(values[0]) != n or len(names) != n + 1 or len(values) != n + 1:
        msg = "GROUP 1040/1041 counts differ"
        raise ValueError(msg)
    return dict(zip(names[1:], values[1:], strict=True))


@dataclass(frozen=True)
class ChebBlocks:
    """One Chebyshev item over a run of 32-day records: ``coef[rec, sub, comp, k]``."""

    t0: FloatArray
    t1: FloatArray
    coef: FloatArray

    def evaluate(self, jd: FloatArray) -> tuple[FloatArray, FloatArray]:
        """Values and time derivatives (per day) at TDB Julian dates ``jd``, shape ``(n, comp)``."""
        rec = np.searchsorted(self.t0, jd, side="right") - 1
        if (rec < 0).any() or (jd > self.t1[np.clip(rec, 0, None)]).any():
            msg = "epoch outside the loaded records"
            raise ValueError(msg)
        nsub = self.coef.shape[1]
        ncoef = self.coef.shape[3]
        span = (self.t1 - self.t0)[rec] / nsub
        off = jd - self.t0[rec]
        sub = np.minimum(np.floor(off / span).astype(np.int64), nsub - 1)
        x = 2.0 * (off - sub * span) / span - 1.0
        tk = np.zeros((ncoef, jd.size))
        dk = np.zeros((ncoef, jd.size))
        tk[0] = 1.0
        if ncoef > 1:
            tk[1] = x
            dk[1] = 1.0
        for k in range(2, ncoef):
            tk[k] = 2.0 * x * tk[k - 1] - tk[k - 2]
            dk[k] = 2.0 * tk[k - 1] + 2.0 * x * dk[k - 1] - dk[k - 2]
        c = self.coef[rec, sub]  # (n, comp, k)
        values = np.einsum("nck,kn->nc", c, tk)
        rates = np.einsum("nck,kn->nc", c, dk) * (2.0 / span)[:, None]
        return values, rates

    def grid(self) -> FloatArray:
        """Return the PHY032-LIBR-PCK-ASCII sampling epochs: record start + 2k days, k = 0 .. 15."""
        steps = np.arange(GRID_PER_RECORD, dtype=np.float64) * GRID_STEP_DAYS
        return (self.t0[:, None] + steps[None, :]).ravel()

    def covers(self, jd: float) -> bool:
        """Return True if a loaded record contains ``jd``."""
        i = int(np.searchsorted(self.t0, jd, side="right")) - 1
        return i >= 0 and jd <= float(self.t1[i])


def read_ascii_item(
    header_text: str, ascii_texts: Iterable[str], item: int, ncomp: int
) -> ChebBlocks:
    """Read one GROUP 1050 item from DE ASCII coefficient files (``ascpNNNNN.440``)."""
    start, ncoef, nsub = group1050(header_text)[item]
    lo = start - 1
    hi = lo + ncoef * ncomp * nsub
    records: dict[float, tuple[float, list[float]]] = {}
    for text in ascii_texts:
        tokens = text.split()
        i = 0
        while i + 1 < len(tokens):
            n = int(tokens[i + 1])
            body = tokens[i + 2 : i + 2 + n]
            if len(body) != n:
                msg = "truncated ASCII record"
                raise ValueError(msg)
            t0 = fortran_float(body[0])
            records[t0] = (fortran_float(body[1]), [fortran_float(t) for t in body[lo:hi]])
            i += 2 + n  # JPL ASCII records are not padded to full lines
    keys = sorted(records)
    coef = np.array([records[k][1] for k in keys]).reshape(len(keys), nsub, ncomp, ncoef)
    return ChebBlocks(
        np.array(keys), np.array([records[k][0] for k in keys]), coef.astype(np.float64)
    )


# ---------------------------------------------------------------------------------------------
# testpo.440, the NAIF PCK, testeph's DEL
# ---------------------------------------------------------------------------------------------


@dataclass(frozen=True)
class TestPoint:
    """One ``testpo`` line: epoch (JD TDB), target, centre, coordinate (1-based) and value."""

    jd: float
    target: int
    center: int
    coord: int
    value: float


def read_testpo(text: str, target: int = LIBRATION_TARGET) -> list[TestPoint]:
    """Return the ``testpo`` points of one target (lines after ``EOT``)."""
    lines = text.splitlines()
    start = next(i for i, line in enumerate(lines) if line.strip() == "EOT") + 1
    out: list[TestPoint] = []
    for line in lines[start:]:
        f = line.split()
        if len(f) < 7 or int(f[3]) != target:
            continue
        out.append(TestPoint(float(f[2]), int(f[3]), int(f[4]), int(f[5]), float(f[6])))
    return out


def testeph_del(point: TestPoint, computed: float, jdepoc: float) -> float:
    """DEL as testeph.f lines 196-200 define it (psi of the librations scaled down)."""
    d = abs(point.value - computed)
    if point.target == LIBRATION_TARGET and point.coord == PSI_COORD:
        d /= 1.0 + PSI_SCALE_PER_YEAR * abs(point.jd - jdepoc) / DAYS_PER_YEAR
    return d


def wrap_pi(x: FloatArray) -> FloatArray:
    """Reduce angle differences to ``(-pi, pi]``."""
    return np.asarray(np.pi - np.mod(np.pi - x, 2.0 * np.pi), dtype=np.float64)


def pck_angles(path: Path, jd: FloatArray) -> tuple[FloatArray, FloatArray]:
    """Euler angles (rad) and rates (rad/day) from a binary PCK via jplephem 2.24."""
    from jplephem.pck import PCK  # noqa: PLC0415 -- REF-004 reader, only needed here

    kernel = PCK.open(str(path))
    try:
        segments = sorted(
            (s for s in kernel.segments if s.body == PCK_BODY), key=lambda s: s.initial_jd
        )
        angles = np.full((jd.size, 3), np.nan)
        rates = np.full((jd.size, 3), np.nan)
        for i, seg in enumerate(segments):
            last = i == len(segments) - 1
            mask = (jd >= seg.initial_jd) & ((jd <= seg.final_jd) if last else (jd < seg.final_jd))
            if mask.any():
                a, r = seg.compute(jd[mask], 0.0, derivative=True)
                angles[mask] = np.asarray(a, dtype=np.float64).T
                rates[mask] = np.asarray(r, dtype=np.float64).T * SECONDS_PER_DAY
        if np.isnan(angles).any():
            msg = "epoch outside the PCK segments"
            raise ValueError(msg)
        return angles, rates
    finally:
        kernel.close()


@dataclass(frozen=True)
class Check:
    """One evaluated vector: its id, the measured value, the bound and where the maximum was."""

    vector_id: str
    measured: float
    allowed: float
    points: int
    where: str
    gating: bool = True

    @property
    def passed(self) -> bool:
        """Pass when ``measured <= allowed`` (every row here has value 0 or a decimal target)."""
        return self.measured <= self.allowed

    def line(self) -> str:
        """One report line."""
        verdict = "PASS" if self.passed else ("FAIL" if self.gating else "REPORTED (non-gating)")
        return (
            f"{verdict:6} {self.vector_id}: {self.measured:.3e} vs bound {self.allowed:.3e}"
            f" over {self.points} points; max at {self.where}"
        )


def _max_testpo(
    points: Sequence[TestPoint], values: FloatArray, rates: FloatArray, jdepoc: float, *, wrap: bool
) -> tuple[float, str]:
    worst = (-1.0, "")
    for p, val, rate in zip(points, values, rates, strict=True):
        computed = float(val[p.coord - 1]) if p.coord <= 3 else float(rate[p.coord - 4])
        if wrap and p.coord <= 3:
            computed = p.value - float(wrap_pi(np.array([p.value - computed]))[0])
        d = testeph_del(p, computed, jdepoc)
        if d > worst[0]:
            worst = (d, f"JD {p.jd} coord {p.coord}")
    return worst


def libration_checks(paths: dict[str, Path], vectors: dict[str, dict[str, Any]]) -> list[Check]:
    """PHY032-LIBR-* rows (PHY-032 acceptance 1)."""
    header_text = paths["de440-header"].read_text(encoding="utf-8")
    jdepoc = Header440.parse(header_text).value("JDEPOC")
    blocks = read_ascii_item(
        header_text,
        (paths[p].read_text(encoding="utf-8") for p in ASCII_PRODUCTS),
        LIBRATION_ITEM,
        LIBRATION_COMPONENTS,
    )
    points = read_testpo(paths["de440-testpo"].read_text(encoding="utf-8"))
    checks: list[Check] = []

    inside = [p for p in points if blocks.covers(p.jd)]
    jd_in = np.array([p.jd for p in inside])
    val, rate = blocks.evaluate(jd_in)
    d, where = _max_testpo(inside, val, rate, jdepoc, wrap=False)
    row = "PHY032-LIBR-ASCII-TESTPO-MAX-DEL"
    checks.append(Check(row, d, bound(vectors[row]), len(inside), where))

    jd_all = np.array([p.jd for p in points])
    pval, prate = pck_angles(paths["naif-moon-pa-de440-bpc"], jd_all)
    d, where = _max_testpo(points, pval, prate, jdepoc, wrap=True)
    row = "PHY032-LIBR-PCK-TESTPO-MAX-DEL"
    checks.append(Check(row, d, bound(vectors[row]), len(points), where))

    grid = blocks.grid()
    aval, arate = blocks.evaluate(grid)
    pval, prate = pck_angles(paths["naif-moon-pa-de440-bpc"], grid)
    diff = np.abs(wrap_pi(pval - aval))
    scale = 1.0 + PSI_SCALE_PER_YEAR * np.abs(grid - jdepoc) / DAYS_PER_YEAR
    diff[:, PSI_COORD - 1] /= scale
    i, c = np.unravel_index(int(np.argmax(diff)), diff.shape)
    row = "PHY032-LIBR-PCK-ASCII-ANGLE-MAX-DEL"
    checks.append(
        Check(row, float(diff[i, c]), bound(vectors[row]), grid.size, f"JD {grid[i]} angle {c + 1}")
    )
    rdiff = np.abs(prate - arate)
    i, c = np.unravel_index(int(np.argmax(rdiff)), rdiff.shape)
    row = "PHY032-LIBR-PCK-ASCII-RATE-MAX-DEL"
    checks.append(
        Check(row, float(rdiff[i, c]), bound(vectors[row]), grid.size, f"JD {grid[i]} rate {c + 1}")
    )
    return checks


# ---------------------------------------------------------------------------------------------
# PHY-031: DE430 mapping and header names
# ---------------------------------------------------------------------------------------------


def decimal_token(token: str) -> Decimal:
    """Parse a header token or printed number as an exact decimal (``D`` exponents allowed)."""
    return Decimal(token.replace("D", "E").replace("d", "e"))


def de430_mapping_checks(header430_text: str, vectors: dict[str, dict[str, Any]]) -> list[Check]:
    """FOLKNER14-HDR430-<NAME> rows (PHY-031 acceptance 5), compared as exact decimals."""
    tokens = header_tokens(header430_text)
    checks: list[Check] = []
    for vid, row in vectors.items():
        if not vid.startswith(HDR430_PREFIX):
            continue
        name = vid.removeprefix(HDR430_PREFIX)
        gating = "blocked_by" not in row
        if name not in tokens:
            checks.append(Check(vid, math.inf, bound(row), 0, f"{name} absent", gating))
            continue
        diff = abs(decimal_token(tokens[name]) - decimal_token(str(row["value"])))
        allowed = Decimal(repr(float(row["tolerance"]["abs"])))
        # Exact decision in decimal; the floats below are for the report only.
        measured = float(diff) if diff > allowed else min(float(diff), float(allowed))
        checks.append(Check(vid, measured, float(allowed), 1, name, gating))
    return checks


def header_name_checks(
    header440_text: str, vectors: dict[str, dict[str, Any]]
) -> tuple[Check, list[str]]:
    """PHY031-HEADER440-MISSING-NAMES: count of PHY-031 names absent from header.440."""
    names = set(header_tokens(header440_text))
    missing = [n for n in PHY031_NAMES if n not in names]
    row = vectors["PHY031-HEADER440-MISSING-NAMES"]
    check = Check(
        "PHY031-HEADER440-MISSING-NAMES",
        float(len(missing)),
        float(row["value"]) + bound(row),
        len(PHY031_NAMES),
        ", ".join(missing) or "none missing",
    )
    return check, missing


# ---------------------------------------------------------------------------------------------
# Command line
# ---------------------------------------------------------------------------------------------


def run(what: str, directory: Path | None) -> list[Check]:
    """Evaluate the requested group(s) of checks."""
    vectors = load_vectors()
    checks: list[Check] = []
    if what in ("libration", "all"):
        checks += libration_checks(product_paths(LIBRATION_PRODUCTS, directory), vectors)
    if what in ("de430-map", "all"):
        p = product_paths(("de430-header",), directory)["de430-header"]
        checks += de430_mapping_checks(p.read_text(encoding="utf-8"), vectors)
    if what in ("header-names", "all"):
        paths = product_paths(("de440-header", "de430-header"), directory)
        check, _ = header_name_checks(paths["de440-header"].read_text(encoding="utf-8"), vectors)
        checks.append(check)
        names430 = set(header_tokens(paths["de430-header"].read_text(encoding="utf-8")))
        absent = [n for n in PHY031_NAMES if n not in names430]
        print(f"info: PHY-031 names absent from header.430_229: {', '.join(absent) or 'none'}")
    return checks


def main(argv: Sequence[str] | None = None) -> int:
    """Run the checks and print one line per vector; exit 1 if a gating vector fails."""
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("what", choices=("libration", "de430-map", "header-names", "all"))
    ap.add_argument("--data-dir", type=Path, default=None, help="default: $FA_DATA_DIR lookup")
    args = ap.parse_args(argv)
    try:
        checks = run(args.what, args.data_dir)
    except DataMissingError as e:
        print(f"m5_lunar_reference: {e}", file=sys.stderr)
        return 2
    for c in checks:
        print(c.line())
    return 1 if any(c.gating and not c.passed for c in checks) else 0


if __name__ == "__main__":
    raise SystemExit(main())
