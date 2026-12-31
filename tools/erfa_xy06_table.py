# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Extract the CIP X, Y series from ERFA's ``xy06.c`` (DEP-009, ADR-0018).

``ferroastro-erfa`` ports ``eraXy06``, the CIP X, Y of the IAU 2006/2000A models from series.
Its tables are copied mechanically with their literal text unchanged, so that a reviewer can
regenerate the Rust file from the ERFA release and diff it: the polynomial ``xyp`` (2 x 6
values), the luni-solar multipliers ``mfals`` (653 frequencies x 5), the planetary multipliers
``mfapl`` (656 frequencies x 14), the amplitude pointers ``nc`` (653 + 656), the amplitudes
``a`` (4755) and the amplitude-usage tables ``jaxy``, ``jasc`` and ``japt`` (20 each). Never
run this on a SOFA file (LIC-004): the input must be ERFA 2.0.1's ``src/xy06.c``.

Usage::

    uv run python erfa_xy06_table.py <erfa>/src/xy06.c --expect-sha256 SHA \
        > ../crates/ferroastro-erfa/src/xy06_table.rs

The input's SHA-256 must equal ``--expect-sha256`` (the pin in ``ferroastro-erfa/PORTING.md``),
otherwise nothing is written and the exit status is 1.

The output starts with the SPDX header, the ERFA copyright and the SHA-256 of the input file.
It also records an FNV-1a 64-bit checksum of all eight tables as this script parses them
(Python ``float`` for the C double literals, ``int`` for the C int literals). A Rust unit test
recomputes it from the compiled tables, so a literal that Rust reads as a different binary64, a
dropped value or a reordered row fails the crate's tests (table integrity).
"""

from __future__ import annotations

import argparse
import hashlib
import itertools
import re
import struct
import sys
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

# Maximum power of T in the polynomials (MAXPT in xy06.c).
MAXPT = 5
# Frequencies: luni-solar (NFLS) and planetary (NFPL); amplitudes (NA); usage-table length.
COUNTS: dict[str, int] = {"mfals": 653, "mfapl": 656, "a": 4755, "usage": 20}
LUNI_SOLAR_MULTIPLIERS = 5
PLANETARY_MULTIPLIERS = 14
U16_MAX = 0xFFFF

FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3
MASK64 = 0xFFFFFFFFFFFFFFFF

COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
ROW = re.compile(r"\{([^{}]*)\}")
INT = re.compile(r"[-+]?\d+")
FLOAT = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")
AMPLITUDES_PER_LINE = 8
POINTERS_PER_LINE = 10

# REUSE-IgnoreStart
HEADER = """\
// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! The series for the CIP X, Y of the IAU 2006/2000A models: the polynomial `xyp`, the
//! fundamental-argument multipliers `mfals` and `mfapl`, the amplitude pointers `nc`, the
//! amplitudes `a` and the amplitude-usage tables `jaxy`, `jasc`, `japt`, copied with their
//! literal text from ERFA 2.0.1 `src/xy06.c` by `tools/erfa_xy06_table.py`. Do not edit by hand.
//!
//! Input `xy06.c` SHA-256: {sha}.
//!
//! Units: `xyp` arcseconds (coefficients of t⁰ … t⁵, t in Julian centuries); `a`
//! microarcseconds (per Julian century to the power given by `japt`). Values are in ERFA's
//! order; [`crate::xy06`] walks them backwards, as ERFA does. The FNV-1a checksum at the end is
//! computed by the generator from the C literals and re-checked by a unit test in `cip.rs`. The
//! ERFA licence is at the end of this file.

/// ERFA `xyp`: the polynomial coefficients of t⁰ … t⁵, arcseconds, X then Y.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static XYP: [[f64; {npoly}]; 2] = [
"""

MFALS_HEADER = """\
];

/// ERFA `mfals`: the luni-solar multipliers `[l, l', F, D, Ω]`, one row per frequency
/// (`NFLS` rows).
#[rustfmt::skip]
pub(crate) static MFALS: [[i8; {nm}]; {rows}] = [
"""

MFAPL_HEADER = """\
];

/// ERFA `mfapl`: the planetary multipliers `[l, l', F, D, Ω, Me, Ve, E, Ma, J, Sa, U, Ne, p_A]`,
/// one row per frequency (`NFPL` rows).
#[rustfmt::skip]
pub(crate) static MFAPL: [[i8; {nm}]; {rows}] = [
"""

NC_HEADER = """\
];

/// ERFA `nc`: for each frequency, luni-solar then planetary, the 1-based index in [`A`] of its
/// first amplitude.
#[rustfmt::skip]
pub(crate) static NC: [u16; {rows}] = [
"""

A_HEADER = """\
];

/// ERFA `a`: the amplitudes, microarcseconds, indexed through [`NC`]. (One amplitude is 3.14 µas,
/// which clippy takes for π.)
#[allow(clippy::unreadable_literal, clippy::excessive_precision, clippy::approx_constant)]
#[rustfmt::skip]
pub(crate) static A: [f64; {rows}] = [
"""

USAGE = """\
];

/// ERFA `jaxy`, `jasc`, `japt`: for the k-th amplitude of a frequency, X (0) or Y (1), sin (0)
/// or cos (1), and the power of t.
pub(crate) static JAXY: [u8; {n}] = [{jaxy}];
/// See [`JAXY`].
pub(crate) static JASC: [u8; {n}] = [{jasc}];
/// See [`JAXY`].
pub(crate) static JAPT: [u8; {n}] = [{japt}];

/// FNV-1a 64-bit checksum of [`XYP`], [`MFALS`], [`MFAPL`], [`NC`], [`A`], [`JAXY`], [`JASC`]
/// and [`JAPT`], in that order, as the generator parsed the C source: each double's binary64
/// bits as a little-endian `u64` and each integer as a little-endian `i64`, row by row.
#[cfg(test)]
pub(crate) const XY06_FNV1A64: u64 = {checksum};

// ERFA licence, retained verbatim (BSD-3-Clause condition 1):
//
"""
# REUSE-IgnoreEnd


@dataclass(frozen=True)
class Tables:
    """The literal text of the eight tables of ``xy06.c``, in source order."""

    xyp: list[list[str]]
    mfals: list[list[str]]
    mfapl: list[list[str]]
    nc: list[str]
    a: list[str]
    usage: dict[str, list[str]]


def _require(pattern: re.Pattern[str], literal: str, name: str) -> str:
    if not pattern.fullmatch(literal):
        msg = f"{name}: unexpected literal {literal!r}"
        raise ValueError(msg)
    return literal


def _body(text: str, marker: str) -> str:
    start = text.index(marker) + len(marker)
    end = text.index("};", start)
    return COMMENT.sub("", text[start:end])


def _fields(body: str) -> list[str]:
    return [field.strip() for field in body.split(",") if field.strip()]


def _count(values: Sequence[object], n: int, name: str) -> None:
    if len(values) != n:
        msg = f"expected {n} values in {name}, found {len(values)}"
        raise ValueError(msg)


def polynomial(text: str) -> list[list[str]]:
    """Return ``xyp`` (X row, then Y row) as literal strings."""
    body = _body(text, "static const double xyp[2][MAXPT+1] = {")
    rows = ROW.findall(body)
    _count(rows, 2, "xyp")
    out = []
    for row in rows:
        values = _fields(row)
        _count(values, MAXPT + 1, "xyp row")
        out.append([_require(FLOAT, x, "xyp") for x in values])
    return out


def multipliers(text: str, name: str, width: int, n_rows: int) -> list[list[str]]:
    """Return the rows of the int multiplier array ``name`` as literal strings."""
    body = _body(text, f"static const int {name}[][{width}] = {{")
    rows = ROW.findall(body)
    _count(rows, n_rows, name)
    out = []
    for i, row in enumerate(rows):
        values = _fields(row)
        if len(values) != width:
            msg = f"{name} row {i}: expected {width} fields, found {len(values)}"
            raise ValueError(msg)
        ints = [_require(INT, x, name) for x in values]
        if any(not -128 <= int(x) <= 127 for x in ints):
            msg = f"{name} row {i}: a multiplier does not fit i8"
            raise ValueError(msg)
        out.append(ints)
    return out


def pointers(text: str, n: int, n_amplitudes: int) -> list[str]:
    """Return ``nc``; check that it starts at 1, never decreases and stays within ``a``."""
    values = [_require(INT, x, "nc") for x in _fields(_body(text, "static const int nc[] = {"))]
    _count(values, n, "nc")
    ints = [int(x) for x in values]
    if ints[0] != 1 or any(b < a for a, b in itertools.pairwise(ints)):
        msg = "nc: pointers must start at 1 and never decrease"
        raise ValueError(msg)
    if ints[-1] > n_amplitudes or ints[-1] > U16_MAX:
        msg = "nc: a pointer is beyond the amplitude table or does not fit u16"
        raise ValueError(msg)
    return values


def amplitudes(text: str, n: int) -> list[str]:
    """Return ``a`` as literal strings, in source order."""
    values = _fields(_body(text, "static const double a[] = {"))
    _count(values, n, "a")
    return [_require(FLOAT, x, "a") for x in values]


def usage(text: str, n: int) -> dict[str, list[str]]:
    """Return ``jaxy``, ``jasc`` and ``japt``; check X/Y, sin/cos and power ranges."""
    limits = {"jaxy": 1, "jasc": 1, "japt": MAXPT}
    out = {}
    for name, top in limits.items():
        values = _fields(_body(text, f"static const int {name}[] = {{"))
        _count(values, n, name)
        ints = [_require(INT, x, name) for x in values]
        if any(not 0 <= int(x) <= top for x in ints):
            msg = f"{name}: a value is outside 0..={top}"
            raise ValueError(msg)
        out[name] = ints
    return out


def extract(text: str, counts: dict[str, int] | None = None) -> Tables:
    """Return the eight tables as literal strings, in source order."""
    c = COUNTS if counts is None else counts
    a = amplitudes(text, c["a"])
    return Tables(
        polynomial(text),
        multipliers(text, "mfals", LUNI_SOLAR_MULTIPLIERS, c["mfals"]),
        multipliers(text, "mfapl", PLANETARY_MULTIPLIERS, c["mfapl"]),
        pointers(text, c["mfals"] + c["mfapl"], len(a)),
        a,
        usage(text, c["usage"]),
    )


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


def checksum(t: Tables) -> int:
    """Checksum of all tables in the byte layout documented on ``XY06_FNV1A64``."""
    out = bytearray()
    for row in t.xyp:
        for c in row:
            out += struct.pack("<d", float(c))
    for rows in (t.mfals, t.mfapl):
        for row in rows:
            for m in row:
                out += struct.pack("<q", int(m))
    for p in t.nc:
        out += struct.pack("<q", int(p))
    for c in t.a:
        out += struct.pack("<d", float(c))
    for values in t.usage.values():
        for u in values:
            out += struct.pack("<q", int(u))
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


def _chunks(values: list[str], n: int) -> list[list[str]]:
    return [values[i : i + n] for i in range(0, len(values), n)]


def _fill(template: str, values: dict[str, str]) -> str:
    for key, value in values.items():
        template = template.replace("{" + key + "}", value)
    return template


def render(t: Tables, sha: str, licence: str) -> str:
    """Render the Rust module text."""
    out = [_fill(HEADER, {"sha": sha, "npoly": str(len(t.xyp[0]))})]
    out.extend("    [" + ", ".join(rust_float(c) for c in row) + "],\n" for row in t.xyp)
    for header, rows in ((MFALS_HEADER, t.mfals), (MFAPL_HEADER, t.mfapl)):
        out.append(_fill(header, {"nm": str(len(rows[0])), "rows": str(len(rows))}))
        out.extend("    [" + ", ".join(str(int(m)) for m in row) + "],\n" for row in rows)
    out.append(_fill(NC_HEADER, {"rows": str(len(t.nc))}))
    out.extend(
        "    " + ", ".join(str(int(p)) for p in chunk) + ",\n"
        for chunk in _chunks(t.nc, POINTERS_PER_LINE)
    )
    out.append(_fill(A_HEADER, {"rows": str(len(t.a))}))
    out.extend(
        "    " + ", ".join(rust_float(c) for c in chunk) + ",\n"
        for chunk in _chunks(t.a, AMPLITUDES_PER_LINE)
    )
    fields = {name: ", ".join(str(int(u)) for u in values) for name, values in t.usage.items()}
    fields["n"] = str(len(t.usage["jaxy"]))
    fields["checksum"] = rust_hex64(checksum(t))
    out.append(_fill(USAGE, fields))
    out.append(licence)
    return "".join(out)


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("xy06_c", type=Path, help="ERFA 2.0.1 src/xy06.c")
    parser.add_argument("--expect-sha256", required=True, help="pinned SHA-256 of the input")
    args = parser.parse_args(argv)
    raw = args.xy06_c.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    if sha != args.expect_sha256:
        print(f"{args.xy06_c}: sha256 {sha} != expected {args.expect_sha256}", file=sys.stderr)
        return 1
    text = raw.decode("utf-8")
    sys.stdout.write(render(extract(text), sha, licence_block(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
