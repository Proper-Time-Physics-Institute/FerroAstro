# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Extract the series for s + XY/2 from ERFA's ``s06.c`` (DEP-009, ADR-0018).

``ferroastro-erfa`` ports ``eraS06``, the CIO locator s of the IAU 2006/2000A models. Its
coefficient tables, the polynomial ``sp`` (6 values) and the Fourier terms ``s0`` … ``s4``
(33, 3, 25, 4 and 1 terms), are copied mechanically with their literal text unchanged, so that
a reviewer can regenerate the Rust file from the ERFA release and diff it. Never run this on a
SOFA file (LIC-004): the input must be ERFA 2.0.1's ``src/s06.c``.

Usage::

    uv run python erfa_s06_table.py <erfa>/src/s06.c --expect-sha256 SHA \
        > ../crates/ferroastro-erfa/src/s06_table.rs

The input's SHA-256 must equal ``--expect-sha256`` (the pin in ``ferroastro-erfa/PORTING.md``),
otherwise nothing is written and the exit status is 1.

The output starts with the SPDX header, the ERFA copyright and the SHA-256 of the input file.
It also records an FNV-1a 64-bit checksum of all six tables as this script parses them (Python
``float`` for the C double literals, ``int`` for the C int literals). A Rust unit test recomputes
it from the compiled tables, so a literal that Rust reads as a different binary64, a dropped row
or a reordered column fails the crate's tests (table integrity).
"""

from __future__ import annotations

import argparse
import hashlib
import re
import struct
import sys
from pathlib import Path

POLYNOMIAL_TERMS = 6
# Terms of order t^0 .. t^4, in ERFA's order (NS0 .. NS4 in s06.c).
SERIES_ROWS: dict[str, int] = {"s0": 33, "s1": 3, "s2": 25, "s3": 4, "s4": 1}
# Each TERM: 8 int multipliers (l, l', F, D, Om, LVe, LE, pA) + 2 doubles (s, c).
MULTIPLIERS = 8
COEFFICIENTS = 2

FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3
MASK64 = 0xFFFFFFFFFFFFFFFF

COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
TERM_ROW = re.compile(r"\{\s*\{([^{}]*)\}\s*,([^{}]*)\}")
INT = re.compile(r"[-+]?\d+")
FLOAT = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")

# REUSE-IgnoreStart
HEADER = """\
// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! The series for s + XY/2 of the IAU 2006/2000A CIO locator: the polynomial `sp` and the
//! Fourier terms `s0` … `s4`, copied with their literal text from ERFA 2.0.1 `src/s06.c` by
//! `tools/erfa_s06_table.py`. Do not edit by hand.
//!
//! Input `s06.c` SHA-256: {sha}.
//!
//! Units: arcseconds (`s0`: arcseconds; `s1` … `s4`: arcseconds per Julian century to the
//! power 1 … 4). Rows are in ERFA's order; [`crate::s06`] sums each series in reverse order, as
//! ERFA does. The FNV-1a checksum at the end is computed by the generator from the C literals
//! and re-checked by a unit test in `cio.rs`. The ERFA licence is at the end of this file.

/// ERFA `sp`: the polynomial part of s + XY/2, coefficients of t⁰ … t⁵, arcseconds.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static SP: [f64; {npoly}] = [
"""

SERIES_HEADER = """\
];

/// ERFA `{name}`: terms of order t^{order}, `([l, l', F, D, Ω, L_Ve, L_E, p_A] multipliers,
/// [s, c])`, where the term is `s·sin(a) + c·cos(a)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static {upper}: [([i8; {nm}], [f64; {nc}]); {rows}] = [
"""

FOOTER = """\
];

/// FNV-1a 64-bit checksum of [`SP`], [`S0`], [`S1`], [`S2`], [`S3`] and [`S4`], in that order,
/// as the generator parsed the C source: each `SP` value's binary64 bits as a little-endian
/// `u64`, then per row of each series each multiplier as a little-endian `i64` and each
/// coefficient's binary64 bits as a little-endian `u64`.
#[cfg(test)]
pub(crate) const S06_FNV1A64: u64 = {checksum};

// ERFA licence, retained verbatim (BSD-3-Clause condition 1):
//
"""
# REUSE-IgnoreEnd

Term = tuple[list[str], list[str]]


def _require(pattern: re.Pattern[str], literal: str, name: str) -> str:
    if not pattern.fullmatch(literal):
        msg = f"{name}: unexpected literal {literal!r}"
        raise ValueError(msg)
    return literal


def _body(text: str, marker: str) -> str:
    start = text.index(marker) + len(marker)
    end = text.index("};", start)
    return COMMENT.sub("", text[start:end])


def polynomial(text: str, n_terms: int = POLYNOMIAL_TERMS) -> list[str]:
    """Return the ``sp`` coefficients as literal strings, in source order."""
    body = _body(text, "static const double sp[] = {")
    values = [field.strip() for field in body.split(",") if field.strip()]
    if len(values) != n_terms:
        msg = f"expected {n_terms} values in sp, found {len(values)}"
        raise ValueError(msg)
    return [_require(FLOAT, x, "sp") for x in values]


def series(text: str, name: str, n_rows: int) -> list[Term]:
    """Return the rows of the ``TERM`` array ``name`` as literal strings, in source order."""
    body = _body(text, f"static const TERM {name}[] = {{")
    rows = TERM_ROW.findall(body)
    if len(rows) != n_rows:
        msg = f"expected {n_rows} rows in {name}, found {len(rows)}"
        raise ValueError(msg)
    out: list[Term] = []
    for i, (mult, coeff) in enumerate(rows):
        m = [x.strip() for x in mult.split(",")]
        c = [x.strip() for x in coeff.split(",")]
        if len(m) != MULTIPLIERS or len(c) != COEFFICIENTS:
            msg = f"{name} row {i}: expected {MULTIPLIERS} + {COEFFICIENTS} fields"
            raise ValueError(msg)
        ints = [_require(INT, x, name) for x in m]
        if any(not -128 <= int(x) <= 127 for x in ints):
            msg = f"{name} row {i}: a multiplier does not fit i8"
            raise ValueError(msg)
        out.append((ints, [_require(FLOAT, x, name) for x in c]))
    return out


def extract(
    text: str,
    n_poly: int = POLYNOMIAL_TERMS,
    rows: dict[str, int] | None = None,
) -> tuple[list[str], dict[str, list[Term]]]:
    """Return ``sp`` and the five series as literal strings, in source order."""
    counts = SERIES_ROWS if rows is None else rows
    return polynomial(text, n_poly), {name: series(text, name, n) for name, n in counts.items()}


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


def checksum(sp: list[str], terms: dict[str, list[Term]]) -> int:
    """Checksum of all tables in the byte layout documented on ``S06_FNV1A64``."""
    out = bytearray()
    for c in sp:
        out += struct.pack("<d", float(c))
    for rows in terms.values():
        for mult, coeff in rows:
            for m in mult:
                out += struct.pack("<q", int(m))
            for c in coeff:
                out += struct.pack("<d", float(c))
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


def render(sp: list[str], terms: dict[str, list[Term]], sha: str, licence: str) -> str:
    """Render the Rust module text."""
    out = [HEADER.replace("{sha}", sha).replace("{npoly}", str(len(sp)))]
    out.extend(f"    {rust_float(c)},\n" for c in sp)
    for order, (name, rows) in enumerate(terms.items()):
        head = SERIES_HEADER
        for key, value in {
            "{name}": name,
            "{order}": str(order),
            "{upper}": name.upper(),
            "{nm}": str(MULTIPLIERS),
            "{nc}": str(COEFFICIENTS),
            "{rows}": str(len(rows)),
        }.items():
            head = head.replace(key, value)
        out.append(head)
        for mult, coeff in rows:
            m = ", ".join(str(int(x)) for x in mult)
            c = ", ".join(rust_float(x) for x in coeff)
            out.append(f"    ([{m}], [{c}]),\n")
    out.append(FOOTER.replace("{checksum}", rust_hex64(checksum(sp, terms))))
    out.append(licence)
    return "".join(out)


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("s06_c", type=Path, help="ERFA 2.0.1 src/s06.c")
    parser.add_argument("--expect-sha256", required=True, help="pinned SHA-256 of the input")
    args = parser.parse_args(argv)
    raw = args.s06_c.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    if sha != args.expect_sha256:
        print(f"{args.s06_c}: sha256 {sha} != expected {args.expect_sha256}", file=sys.stderr)
        return 1
    text = raw.decode("utf-8")
    sp, terms = extract(text)
    sys.stdout.write(render(sp, terms, sha, licence_block(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
