# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
r"""Extract ERFA ``t_erfa_c.c`` reference values as ADR-0004 vectors (DEP-009, LIC-004).

Every ``vvd(val, valok, dval, func, test, status)`` call in the named ``t_<routine>`` test
functions of ERFA 2.0.1's ``src/t_erfa_c.c`` becomes one ``[[vector]]`` whose ``value`` is the
literal text of ``valok`` and whose ``tolerance.abs`` is ``dval``, both unchanged. The id is
``ERFA-T-<ROUTINE>-<TEST>`` (``VALUE`` when ERFA's test label is empty), as in
``tests/vectors/erfa-t_erfa_c-precession.toml``. The routine call is quoted in ``quantity`` and the
``vvd`` line number in ``source``, so a reviewer can find each row in the cited file.

Never run this on a SOFA file (LIC-004): the input must be ERFA's ``src/t_erfa_c.c``, whose SHA-256
is checked against ``--expect-sha256``. The output starts with no header: the caller prepends the
file header and appends the ERFA licence block.

Usage::

    uv run python erfa_t_erfa_c_vectors.py <erfa>/src/t_erfa_c.c --expect-sha256 SHA \
        --requirement PHY-024 --routines fal03 nut06a ... > rows.toml
"""

from __future__ import annotations

import argparse
import hashlib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

VVD = "vvd("
LABEL = re.compile(r'^"([^"]*)"$')
MATRIX_LABEL = re.compile(r"^[a-z]*[1-3][1-3]$")
NUMBER = re.compile(r"^[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$")


@dataclass(frozen=True)
class Check:
    """One ``vvd`` call of a ``t_erfa_c.c`` test function."""

    routine: str
    line: int
    expr: str
    expected: str
    tolerance: str
    func: str
    label: str
    call: str

    @property
    def vector_id(self) -> str:
        """``ERFA-T-<ROUTINE>-<LABEL>`` in the schema's id alphabet."""
        tail = re.sub(r"[^A-Z0-9]+", "-", self.label.upper()).strip("-") or "VALUE"
        return f"ERFA-T-{self.routine.upper()}-{tail}"

    @property
    def unit(self) -> str:
        """``1`` for a matrix element (label ``11`` … ``33``, optionally prefixed), else ``rad``."""
        return "1" if MATRIX_LABEL.match(self.label) else "rad"


def split_args(text: str) -> list[str]:
    """Split a C argument list at top-level commas."""
    args: list[str] = []
    cur: list[str] = []
    depth = 0
    for ch in text:
        if ch == "," and depth == 0:
            args.append("".join(cur).strip())
            cur = []
            continue
        depth += {"(": 1, "[": 1, ")": -1, "]": -1}.get(ch, 0)
        cur.append(ch)
    args.append("".join(cur).strip())
    return args


def function_body(text: str, routine: str) -> tuple[str, int]:
    """Return the body of ``static void t_<routine>(int *status)`` and its first line number."""
    head = re.search(rf"^static void t_{re.escape(routine)}\(int \*status\)\s*$", text, re.M)
    if head is None:
        msg = f"t_{routine} not found in t_erfa_c.c"
        raise ValueError(msg)
    end = text.index("\n}\n", head.end())
    return text[head.end() : end], text.count("\n", 0, head.end()) + 1


def checks(text: str, routine: str) -> list[Check]:
    """All ``vvd`` calls of ``t_<routine>`` in source order."""
    body, first_line = function_body(text, routine)
    no_comments = re.sub(r"/\*.*?\*/", lambda m: re.sub(r"[^\n]", " ", m.group()), body, flags=re.S)
    call_re = re.compile(rf"era{re.escape(routine.capitalize())}\s*\(")
    call_match = call_re.search(no_comments)
    out: list[Check] = []
    pos = 0
    while (start := no_comments.find(VVD, pos)) >= 0:
        depth, i = 1, start + len(VVD)
        while depth:
            depth += {"(": 1, ")": -1}.get(no_comments[i], 0)
            i += 1
        args = split_args(no_comments[start + len(VVD) : i - 1])
        pos = i
        if len(args) != 6:
            msg = f"t_{routine}: vvd call with {len(args)} arguments"
            raise ValueError(msg)
        expr, expected, tol, func, label, _ = args
        expected, tol = (" ".join(a.split()) for a in (expected, tol))
        if not NUMBER.match(expected) or not NUMBER.match(tol):
            msg = f"t_{routine}: non-literal expected value or tolerance {expected!r}, {tol!r}"
            raise ValueError(msg)
        fm, lm = LABEL.match(func), LABEL.match(label)
        if fm is None or lm is None:
            msg = f"t_{routine}: function/test labels are not string literals"
            raise ValueError(msg)
        call = ""
        if call_match is not None:
            j, depth = call_match.end(), 1
            while depth:
                depth += {"(": 1, ")": -1}.get(no_comments[j], 0)
                j += 1
            call = " ".join(no_comments[call_match.start() : j].split())
        out.append(
            Check(
                routine=routine,
                line=first_line + no_comments.count("\n", 0, start),
                expr=" ".join(expr.split()),
                expected=expected,
                tolerance=tol,
                func=fm.group(1),
                label=lm.group(1),
                call=call,
            )
        )
    if not out:
        msg = f"t_{routine} has no vvd calls"
        raise ValueError(msg)
    return out


def toml_float(literal: str) -> str:
    """Render a C double literal as a TOML float (TOML needs ``1e-12``, ``0`` as floats)."""
    value = float(literal)
    return repr(value)


@dataclass(frozen=True)
class Provenance:
    """The fields shared by every extracted row."""

    requirement: list[str]
    citation: str
    retrieved: str
    generated_by: str
    verified_by: str


def render(c: Check, p: Provenance) -> str:
    """One ``[[vector]]`` table."""
    req = ", ".join(f'"{r}"' for r in p.requirement)
    called = f" (call: {c.call})" if c.call else ""
    rationale = (
        "ERFA's own acceptance tolerance (dval) for this output in t_erfa_c.c, unchanged "
        "(DEP-009: reproduce ERFA's reference values)."
    )
    if float(c.tolerance) == 0.0:
        rationale += " abs = 0 means ERFA requires an exact result."
    return (
        "[[vector]]\n"
        f'id = "{c.vector_id}"\n'
        f"requirement = [{req}]\n"
        f'quantity = "{c.func} output {c.expr} in t_erfa_c.c t_{c.routine}{called}"\n'
        f'value = "{c.expected}"\n'
        f'unit = "{c.unit}"\n'
        'kind = "computed-reference"\n'
        f'source = "ERFA 2.0.1 regression test t_{c.routine} in src/t_erfa_c.c line {c.line}: '
        f"vvd({c.expr}, expected, dval). Value and tolerance (dval) are copied verbatim from that "
        "call by tools/erfa_t_erfa_c_vectors.py; the call arguments are repeated, line-marked, in "
        'the test."\n'
        f'citation = "{p.citation}"\n'
        f'retrieved = "{p.retrieved}"\n'
        f'generated_by = "{p.generated_by}"\n'
        'engine = { name = "ERFA t_erfa_c reference values", version = "ERFA 2.0.1 (SOFA '
        '20231011)", settings = "C double; arguments as in the cited call" }\n'
        f"tolerance = {{ abs = {toml_float(c.tolerance)} }}\n"
        f'tolerance_rationale = "{rationale}"\n'
        f'verified_by = "{p.verified_by}"\n'
    )


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0] if __doc__ else None)
    parser.add_argument("source", type=Path, help="ERFA 2.0.1 src/t_erfa_c.c")
    parser.add_argument("--expect-sha256", required=True)
    parser.add_argument("--routines", nargs="+", required=True)
    parser.add_argument("--requirement", action="append", required=True)
    parser.add_argument("--citation", required=True)
    parser.add_argument("--retrieved", required=True)
    parser.add_argument("--generated-by", required=True)
    parser.add_argument("--verified-by", required=True)
    args = parser.parse_args(argv)
    raw = args.source.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    if sha != args.expect_sha256:
        print(f"{args.source}: sha256 {sha} != expected {args.expect_sha256}", file=sys.stderr)
        return 1
    text = raw.decode("utf-8")
    prov = Provenance(
        args.requirement, args.citation, args.retrieved, args.generated_by, args.verified_by
    )
    seen: set[str] = set()
    blocks = []
    for routine in args.routines:
        for c in checks(text, routine):
            if c.vector_id in seen:
                print(f"duplicate id {c.vector_id}", file=sys.stderr)
                return 1
            seen.add(c.vector_id)
            blocks.append(render(c, prov))
    sys.stdout.write("\n".join(blocks))
    print(f"{len(blocks)} rows from {len(args.routines)} routines", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
