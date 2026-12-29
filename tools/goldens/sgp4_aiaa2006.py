# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
r"""Transcribe the SGP4 verification tables of AIAA 2006-6753 Rev 3 into two golden CSVs (CLK-007).

ADR-0023 section 2 ("SGP4 verification vectors"): the test TLEs of Appendix D and the
``TCPPVER.OUT`` results of Appendix E of Vallado, Crawford, Hujsak & Kelso, "Revisiting Spacetrack
Report #3" (AIAA 2006-6753, Rev 3), are registered as data before any SGP4 code exists.

**Clean room.** The PDF also holds "Appendix F - Computer Code Listing", which must never be read
(CLK-007). This tool therefore extracts only the fixed page ranges of Appendices D and E, checks the
PDF's SHA-256 first, and refuses a page that looks like source code. The page ranges and the pin
are recorded in ``docs/validation/sgp4-reading-note.md``. The PDF itself is never committed.

**TLE columns.** ``pdftotext`` collapses the fixed-column spacing of the printed TLEs. Each line is
rebuilt at its standard columns from its whitespace-separated fields (:func:`line1`,
:func:`line2`), and the rebuilt line must pass the TLE modulo-10 checksum, which is printed as its
last digit. A transcription or column error almost always breaks that checksum.

Outputs (in ``--out-dir``, default ``tests/goldens/``):

``sgp4-aiaa2006-tle.csv``
    every Appendix D case, in printed order: case number, catalogue number, branch (``near``
    or ``deep`` from the period 1440/n at the 225 min boundary), ``in_scope`` (near-Earth only,
    ADR-0023 section 2), the start, stop and step in minutes from epoch, and the two lines;
``sgp4-aiaa2006-tcppver.csv``
    the Appendix E rows of the in-scope cases: minutes from epoch, TEME position (km) and
    velocity (km/s) as printed, and the printed UTC date fields (empty on the epoch row, where
    none is printed).

Usage::

    uv run python goldens/sgp4_aiaa2006.py AIAA-2006-6753-Rev3.pdf [--out-dir DIR]
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import subprocess
import sys
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PDF_SHA256 = "3720341442fcda0d22c51c1803700e0921b63872e85f9576772ba28d4ec1d07d"
PDF_PAGES = 94
#: Appendix D (test case listing) and Appendix E (test case results listing). Appendix F, the code
#: listing, starts on page 49 and is never extracted by this tool (an earlier page-locating scan
#: did extract it in memory; see the reading note, section 2, incident).
APPENDIX_D = (34, 35)
APPENDIX_E = (36, 48)
FIRST_FORBIDDEN_PAGE = 49
#: Deep-space branch from a period of 225 minutes or more (ADR-0023 section 2).
DEEP_SPACE_PERIOD_MIN = 225.0
MINUTES_PER_DAY = 1440.0
TLE_LENGTH = 69
CODE_MARKERS = re.compile(r"[;{}]|#include|\bvoid\b|\bdouble\b\s+\w+\s*\(")
#: The reference engine whose output Appendix E prints (TST-003 ``engine``).
ENGINE = (
    "AIAA 2006-6753 authors' SGP4 (TCPPVER.OUT, Appendix E), Rev 3; WGS-72, options 'a' and '72', "
    "Lyddane choice with the perturbed inclination"
)


def git_head() -> str:
    """Return ``<sha>`` of HEAD, with ``-dirty`` if this script has uncommitted changes.

    ``FA_GENERATOR_SHA`` overrides it, as in the other golden generators.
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


def pdftotext(pdf: Path, first: int, last: int) -> list[str]:
    """Return the ``-layout`` text lines of pages ``first..last``, refusing Appendix F pages."""
    if last >= FIRST_FORBIDDEN_PAGE:
        raise SystemExit(f"refused: page {last} is at or past Appendix F (page 49)")
    out = subprocess.run(  # noqa: S603
        ["pdftotext", "-layout", "-f", str(first), "-l", str(last), str(pdf), "-"],  # noqa: S607
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    lines = out.splitlines()
    if any(CODE_MARKERS.search(line) for line in lines):
        raise SystemExit(f"refused: pages {first}-{last} contain source-code markers")
    return lines


def checksum(line: str) -> int:
    """TLE checksum: digits plus one per minus sign over columns 1-68, modulo 10."""
    return sum(int(c) if c.isdigit() else (1 if c == "-" else 0) for c in line[:68]) % 10


def line1(fields: Sequence[str]) -> str:
    """Rebuild TLE line 1 at its standard columns from its printed fields."""
    f = list(fields)
    if f[0] != "1":
        raise ValueError(f"not a line 1: {fields}")
    sat = f[1]
    rest = f[2:]
    intl = rest.pop(0) if not re.fullmatch(r"\d{5}\.\d+", rest[0]) else ""
    epoch, ndot, nddot, bstar = rest[0], rest[1], rest[2], rest[3]
    tail = rest[4:]
    eph = tail[0] if len(tail) == 2 else " "
    elset_chk = tail[-1]
    text = (
        f"1 {sat:<6}{'':1}{intl:<8} {epoch:>14} {ndot:>10} {nddot:>8} {bstar:>8} {eph:1} "
        f"{elset_chk:>5}"
    )
    return text


def line2(fields: Sequence[str]) -> tuple[str, tuple[str, str, str]]:
    """Rebuild TLE line 2; return it and the appended (start, stop, step) minutes."""
    f = list(fields)
    if f[0] != "2":
        raise ValueError(f"not a line 2: {fields}")
    sat, incl, raan, ecc, argp, anom = f[1:7]
    extra = (f[-3], f[-2], f[-1])
    joined = "".join(f[7:-3])
    dot = joined.index(".")
    mean_motion = joined[: dot + 9]
    rev_chk = joined[dot + 9 :]
    text = (
        f"2 {sat:<5} {incl:>8} {raan:>8} {ecc:>7} {argp:>8} {anom:>8} {mean_motion:>11}{rev_chk:>6}"
    )
    return text, extra


@dataclass(frozen=True)
class Case:
    """One Appendix D test case."""

    number: int
    satnum: int
    line1: str
    line2: str
    start: str
    stop: str
    step: str

    @property
    def mean_motion(self) -> float:
        """Printed mean motion, revolutions per day."""
        return float(self.line2[52:63])

    @property
    def branch(self) -> str:
        """``deep`` when 1440/n is 225 minutes or more, else ``near``."""
        return "deep" if MINUTES_PER_DAY / self.mean_motion >= DEEP_SPACE_PERIOD_MIN else "near"


def parse_cases(lines: Sequence[str]) -> list[Case]:
    """Pair the line-1 and line-2 records of Appendix D, in printed order."""
    cases: list[Case] = []
    pending: str | None = None
    for raw in lines:
        fields = raw.split()
        if not fields or fields[0] not in {"1", "2"} or len(fields) < 6:
            continue
        if fields[0] == "1":
            pending = line1(fields)
            continue
        if pending is None:
            raise ValueError(f"line 2 without line 1: {raw!r}")
        l2, (start, stop, step) = line2(fields)
        for tle in (pending, l2):
            if len(tle) != TLE_LENGTH:
                raise ValueError(f"rebuilt line has {len(tle)} columns: {tle!r}")
        cases.append(Case(len(cases) + 1, int(l2[2:7]), pending, l2, start, stop, step))
        pending = None
    return cases


NUMBER = r"-?\d+\.\d+"
ROW = re.compile(
    rf"^\s*(?P<mfe>{NUMBER})\s+(?P<x>{NUMBER})\s+(?P<y>{NUMBER})\s+(?P<z>{NUMBER})"
    rf"\s+(?P<vx>{NUMBER})\s+(?P<vy>{NUMBER})\s+(?P<vz>{NUMBER})"
    r"(?:\s+(?:\d+\s+)?(?P<year>\d{4})\s+(?P<month>\d+)\s+(?P<day>\d+)\s+"
    r"(?P<hour>\d+):\s*(?P<minute>\d+):\s*(?P<second>\d+\.\d+))?\s*$"
)
HEADER = re.compile(r"^(\d+) xx\s*$")


def parse_results(lines: Sequence[str]) -> list[tuple[int, list[dict[str, str]]]]:
    """Split Appendix E into (catalogue number, rows) blocks, in printed order."""
    blocks: list[tuple[int, list[dict[str, str]]]] = []
    for raw in lines:
        if m := HEADER.match(raw):
            blocks.append((int(m.group(1)), []))
            continue
        if m := ROW.match(raw):
            if not blocks:
                raise ValueError(f"row before the first case header: {raw!r}")
            row = {k: (v or "") for k, v in m.groupdict().items()}
            blocks[-1][1].append(row)
    return blocks


TLE_COLUMNS = ["case", "satnum", "branch", "in_scope", "start_min", "stop_min", "step_min"]
ROW_COLUMNS = ["mfe", "x", "y", "z", "vx", "vy", "vz", "year", "month", "day", "hour", "minute"]
ROW_COLUMNS += ["second"]
CSV_ROW_NAMES = ["case", "satnum", "mfe_min", "x_km", "y_km", "z_km", "vx_km_s", "vy_km_s"]
CSV_ROW_NAMES += ["vz_km_s", "year", "month", "day", "hour", "minute", "second"]


def header(title: str, rows: int, units: str) -> list[str]:
    """Comment header of a golden CSV."""
    # REUSE-IgnoreStart (header text written into the CSV, not this file's licence)
    spdx = [
        "# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute",
        "# SPDX-License-Identifier: Apache-2.0",
    ]
    # REUSE-IgnoreEnd
    return [
        *spdx,
        f"# {title}",
        "# source: D. A. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, 'Revisiting Spacetrack "
        "Report #3: Rev 3', AIAA 2006-6753-Rev3 (celestrak.org/publications/AIAA/2006-6753/, "
        f"AIAA-2006-6753-Rev3.pdf sha256 {PDF_SHA256})",
        f"# generated_by: tools/goldens/sgp4_aiaa2006.py@{git_head()}",
        f"# engine: {ENGINE}",
        "# transcribed_by: tools/goldens/sgp4_aiaa2006.py from pdftotext -layout of pages "
        f"{APPENDIX_D[0]}-{APPENDIX_D[1]} (Appendix D) and {APPENDIX_E[0]}-{APPENDIX_E[1]} "
        "(Appendix E) only; see docs/validation/sgp4-reading-note.md",
        f"# rows: {rows}",
        f"# units: {units}",
    ]


def main(argv: Sequence[str]) -> int:
    """Check the PDF pin, extract Appendices D and E, write the two CSVs."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("pdf", type=Path)
    parser.add_argument("--out-dir", type=Path, default=ROOT / "tests" / "goldens")
    args = parser.parse_args(argv)
    sha = hashlib.sha256(args.pdf.read_bytes()).hexdigest()
    if sha != PDF_SHA256:
        raise SystemExit(f"refused: {args.pdf} sha256 {sha} is not the pinned {PDF_SHA256}")

    cases = parse_cases(pdftotext(args.pdf, *APPENDIX_D))
    for case in cases:
        for tle in (case.line1, case.line2):
            if case.branch == "near" and checksum(tle) != int(tle[68]):
                raise SystemExit(f"case {case.number}: checksum fails for {tle!r}")
    blocks = parse_results(pdftotext(args.pdf, *APPENDIX_E))
    if [s for s, _ in blocks] != [c.satnum for c in cases]:
        raise SystemExit("Appendix E blocks are not in Appendix D order")

    tle_out = [",".join([*TLE_COLUMNS, "line1", "line2"])]
    for c in cases:
        scope = "true" if c.branch == "near" else "false"
        tle_out.append(
            f"{c.number},{c.satnum},{c.branch},{scope},{c.start},{c.stop},{c.step},"
            f"{c.line1},{c.line2}"
        )
    tle_lines = (
        header(
            "AIAA 2006-6753 Rev 3, Appendix D (SGP4-VER.TLE): "
            "test TLEs rebuilt at standard columns",
            len(cases),
            "start_min, stop_min, step_min: minutes from the TLE epoch, as appended to line 2 "
            "in the listing; branch from 1440/n at 225 min; in_scope = near-Earth "
            "(ADR-0023 section 2)",
        )
        + tle_out
    )

    row_out = [",".join(CSV_ROW_NAMES)]
    for case, (_, rows) in zip(cases, blocks, strict=True):
        if case.branch != "near":
            continue
        for row in rows:
            row_out.append(
                ",".join([str(case.number), str(case.satnum)] + [row[k] for k in ROW_COLUMNS])
            )
    row_lines = (
        header(
            "AIAA 2006-6753 Rev 3, Appendix E (TCPPVER.OUT): near-Earth cases only, TEME of date, "
            "WGS-72, options 'a' and '72', Lyddane choice with the perturbed inclination",
            len(row_out) - 1,
            "mfe_min: minutes from epoch; x, y, z: km; vx, vy, vz: km/s; year..second: the printed "
            "UTC fields (empty on the epoch row)",
        )
        + row_out
    )

    args.out_dir.mkdir(parents=True, exist_ok=True)
    (args.out_dir / "sgp4-aiaa2006-tle.csv").write_text("\n".join(tle_lines) + "\n", "utf-8")
    (args.out_dir / "sgp4-aiaa2006-tcppver.csv").write_text("\n".join(row_lines) + "\n", "utf-8")
    print(f"{len(cases)} cases, {len(row_out) - 1} near-Earth result rows", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
