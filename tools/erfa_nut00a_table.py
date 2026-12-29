# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Extract the IAU 2000A (MHB2000) nutation series from ERFA's ``nut00a.c`` (DEP-009, ADR-0018).

``ferroastro-erfa`` ports ``eraNut00a``. Its two coefficient tables, the luni-solar ``xls``
(678 terms) and the planetary ``xpl`` (687 terms), are copied mechanically with their literal
text unchanged, so that a reviewer can regenerate the Rust file from the ERFA release and diff
it. Never run this on a SOFA file (LIC-004): the input must be ERFA 2.0.1's ``src/nut00a.c``.

Usage::

    uv run python erfa_nut00a_table.py <erfa>/src/nut00a.c --expect-sha256 SHA \
        > ../crates/ferroastro-erfa/src/nut00a_table.rs

The input's SHA-256 must equal ``--expect-sha256`` (the pin in ``ferroastro-erfa/PORTING.md``),
otherwise nothing is written and the exit status is 1.

The output starts with the SPDX header, the ERFA copyright and the SHA-256 of the input file.
It also records, per table, an FNV-1a 64-bit checksum of the values as this script parses them
(Python ``float`` for the C double literals, ``int`` for the C int literals). A Rust unit test
recomputes the checksum from the compiled table, so a literal that Rust reads as a different
binary64, a dropped row or a reordered column fails the build's tests (table integrity).
"""

from __future__ import annotations

import argparse
import hashlib
import re
import struct
import sys
from pathlib import Path

LUNI_SOLAR_ROWS = 678
PLANETARY_ROWS = 687
# xls: 5 int multipliers (l, l', F, D, Om) + 6 double coefficients (sp, spt, cp, ce, cet, se).
LUNI_SOLAR_INTS = 5
LUNI_SOLAR_FLOATS = 6
# xpl: 13 int multipliers (l, F, D, Om, Me..Ne, pa) + 4 int coefficients (sp, cp, se, ce).
PLANETARY_INTS = 13
PLANETARY_COEFFS = 4

FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3
MASK64 = 0xFFFFFFFFFFFFFFFF

COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
ROW = re.compile(r"\{([^{}]*)\}")
INT = re.compile(r"[-+]?\d+")
FLOAT = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")

# REUSE-IgnoreStart
HEADER = """\
// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! IAU 2000A (MHB2000) nutation series: the luni-solar table `xls` ({nls} terms) and the
//! planetary table `xpl` ({npl} terms), copied with their literal text from ERFA 2.0.1
//! `src/nut00a.c` by `tools/erfa_nut00a_table.py`. Do not edit by hand.
//!
//! Input `nut00a.c` SHA-256: {sha}.
//!
//! Units: 0.1 microarcsecond (luni-solar `spt` and `cet`: 0.1 microarcsecond per Julian
//! century). Rows are in ERFA's order; [`crate::nut00a`] sums them in reverse order, as ERFA
//! does. The FNV-1a checksums at the end are computed by the generator from the C literals and
//! re-checked by a unit test in `nutation.rs`. The ERFA licence is at the end of this file.

/// ERFA `xls`: `([l, l', F, D, Ω] multipliers, [sp, spt, cp, ce, cet, se])`, where the
/// longitude term is `(sp + spt·t)·sin(arg) + cp·cos(arg)` and the obliquity term
/// `(ce + cet·t)·cos(arg) + se·sin(arg)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static XLS: [([i8; {nli}], [f64; {nlf}]); {nls}] = [
"""

PLANETARY_HEADER = """\
];

/// ERFA `xpl`: `([l, F, D, Ω, Me, Ve, E, Ma, J, Sa, U, Ne, pa] multipliers, [sp, cp, se, ce])`,
/// where the longitude term is `sp·sin(arg) + cp·cos(arg)` and the obliquity term
/// `se·sin(arg) + ce·cos(arg)`. ERFA stores the coefficients as C `int`.
#[allow(clippy::unreadable_literal)]
#[rustfmt::skip]
pub(crate) static XPL: [([i8; {npi}], [i16; {npc}]); {npl}] = [
"""

FOOTER = """\
];

/// FNV-1a 64-bit checksum of [`XLS`] as the generator parsed the C source: per row, each
/// multiplier as a little-endian `i64`, then each coefficient's binary64 bits as a
/// little-endian `u64`.
#[cfg(test)]
pub(crate) const XLS_FNV1A64: u64 = {xls_sum:#018x};

/// FNV-1a 64-bit checksum of [`XPL`] as the generator parsed the C source: per row, each
/// multiplier and then each coefficient as a little-endian `i64`.
#[cfg(test)]
pub(crate) const XPL_FNV1A64: u64 = {xpl_sum:#018x};

// ERFA licence, retained verbatim (BSD-3-Clause condition 1):
//
"""
# REUSE-IgnoreEnd

LuniSolarRow = tuple[list[str], list[str]]
PlanetaryRow = tuple[list[str], list[str]]


def table_rows(text: str, name: str) -> list[list[str]]:
    """Return the rows of the C struct array ``name`` as lists of literal strings."""
    marker = f"}} {name}[] = {{"
    start = text.index(marker) + len(marker)
    end = text.index("};", start)
    body = COMMENT.sub("", text[start:end])
    return [[field.strip() for field in row.split(",")] for row in ROW.findall(body)]


def _check(rows: list[list[str]], name: str, n_rows: int, n_fields: int) -> None:
    if len(rows) != n_rows:
        msg = f"expected {n_rows} rows in {name}, found {len(rows)}"
        raise ValueError(msg)
    for i, row in enumerate(rows):
        if len(row) != n_fields:
            msg = f"{name} row {i}: expected {n_fields} fields, found {len(row)}"
            raise ValueError(msg)


def _require(pattern: re.Pattern[str], literal: str, name: str) -> str:
    if not pattern.fullmatch(literal):
        msg = f"{name}: unexpected literal {literal!r}"
        raise ValueError(msg)
    return literal


def extract(
    text: str,
    luni_solar_rows: int = LUNI_SOLAR_ROWS,
    planetary_rows: int = PLANETARY_ROWS,
) -> tuple[list[LuniSolarRow], list[PlanetaryRow]]:
    """Return the ``xls`` and ``xpl`` rows as literal strings, in source order."""
    xls = table_rows(text, "xls")
    _check(xls, "xls", luni_solar_rows, LUNI_SOLAR_INTS + LUNI_SOLAR_FLOATS)
    xpl = table_rows(text, "xpl")
    _check(xpl, "xpl", planetary_rows, PLANETARY_INTS + PLANETARY_COEFFS)
    ls = [
        (
            [_require(INT, x, "xls") for x in row[:LUNI_SOLAR_INTS]],
            [_require(FLOAT, x, "xls") for x in row[LUNI_SOLAR_INTS:]],
        )
        for row in xls
    ]
    pl = [
        (
            [_require(INT, x, "xpl") for x in row[:PLANETARY_INTS]],
            [_require(INT, x, "xpl") for x in row[PLANETARY_INTS:]],
        )
        for row in xpl
    ]
    for mult, _ in ls + pl:
        if any(not -128 <= int(m) <= 127 for m in mult):
            msg = "a multiplier does not fit i8"
            raise ValueError(msg)
    for _, coeff in pl:
        if any(not -32768 <= int(c) <= 32767 for c in coeff):
            msg = "a planetary coefficient does not fit i16"
            raise ValueError(msg)
    return ls, pl


def rust_float(literal: str) -> str:
    """Make a C double literal a valid Rust f64 literal (``.5`` -> ``0.5``, ``2`` -> ``2.0``)."""
    lit = literal.lstrip("+")
    sign = ""
    if lit.startswith("-"):
        sign, lit = "-", lit[1:]
    if lit.startswith("."):
        lit = "0" + lit
    mantissa, sep, exponent = lit.lower().partition("e")
    if mantissa.endswith("."):
        mantissa += "0"
    if "." not in mantissa:
        mantissa += ".0"
    return sign + mantissa + sep + exponent


def rust_int(literal: str) -> str:
    """Make a C int literal a Rust integer literal (drop a leading ``+``)."""
    return str(int(literal))


def rust_hex64(value: int) -> str:
    """Format a 64-bit value as a Rust hex literal in groups of four digits."""
    digits = f"{value:016x}"
    return "0x" + "_".join(digits[i : i + 4] for i in range(0, 16, 4))


def fnv1a64(data: bytes) -> int:
    """FNV-1a, 64-bit."""
    h = FNV_OFFSET
    for byte in data:
        h ^= byte
        h = (h * FNV_PRIME) & MASK64
    return h


def checksum_luni_solar(rows: list[LuniSolarRow]) -> int:
    """Checksum of ``xls`` in the byte layout documented on ``XLS_FNV1A64``."""
    out = bytearray()
    for mult, coeff in rows:
        for m in mult:
            out += struct.pack("<q", int(m))
        for c in coeff:
            out += struct.pack("<d", float(c))
    return fnv1a64(bytes(out))


def checksum_planetary(rows: list[PlanetaryRow]) -> int:
    """Checksum of ``xpl`` in the byte layout documented on ``XPL_FNV1A64``."""
    out = bytearray()
    for mult, coeff in rows:
        for v in mult + coeff:
            out += struct.pack("<q", int(v))
    return fnv1a64(bytes(out))


def licence_block(text: str) -> str:
    """Return the ERFA licence comment at the end of the file as ``//`` comment lines.

    BSD-3-Clause condition 1 asks source redistributions to retain the notice, the conditions
    and the disclaimer, so every ported file carries them verbatim.
    """
    marker = "**  Copyright (C) 2013-2023, NumFOCUS Foundation."
    start = text.index(marker, text.index(marker) + 1)
    end = text.index("POSSIBILITY OF SUCH DAMAGE.", start) + len("POSSIBILITY OF SUCH DAMAGE.")
    lines = []
    for line in text[start:end].splitlines():
        body = line.removeprefix("**").removeprefix("  ").rstrip()
        lines.append(f"// {body}" if body else "//")
    return "\n".join(lines) + "\n"


def render(ls: list[LuniSolarRow], pl: list[PlanetaryRow], sha: str, licence: str) -> str:
    """Render the Rust module text."""
    fields = {
        "{sha}": sha,
        "{nls}": str(len(ls)),
        "{npl}": str(len(pl)),
        "{nli}": str(LUNI_SOLAR_INTS),
        "{nlf}": str(LUNI_SOLAR_FLOATS),
        "{npi}": str(PLANETARY_INTS),
        "{npc}": str(PLANETARY_COEFFS),
    }
    head = HEADER
    planetary_head = PLANETARY_HEADER
    for key, value in fields.items():
        head = head.replace(key, value)
        planetary_head = planetary_head.replace(key, value)
    out = [head]
    for mult, coeff in ls:
        m = ", ".join(rust_int(x) for x in mult)
        c = ", ".join(rust_float(x) for x in coeff)
        out.append(f"    ([{m}], [{c}]),\n")
    out.append(planetary_head)
    for mult, coeff in pl:
        m = ", ".join(rust_int(x) for x in mult)
        c = ", ".join(rust_int(x) for x in coeff)
        out.append(f"    ([{m}], [{c}]),\n")
    footer = FOOTER.replace("{xls_sum:#018x}", rust_hex64(checksum_luni_solar(ls))).replace(
        "{xpl_sum:#018x}", rust_hex64(checksum_planetary(pl))
    )
    out.append(footer)
    out.append(licence)
    return "".join(out)


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("nut00a_c", type=Path, help="ERFA 2.0.1 src/nut00a.c")
    parser.add_argument("--expect-sha256", required=True, help="pinned SHA-256 of the input")
    args = parser.parse_args(argv)
    raw = args.nut00a_c.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    if sha != args.expect_sha256:
        print(f"{args.nut00a_c}: sha256 {sha} != expected {args.expect_sha256}", file=sys.stderr)
        return 1
    text = raw.decode("utf-8")
    ls, pl = extract(text)
    sys.stdout.write(render(ls, pl, sha, licence_block(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
