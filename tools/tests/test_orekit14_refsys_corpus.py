# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Pins of the ferroastro-refsys orekit14 corpora (ORK-007, ORK-004; OREKIT-PORT-PLAN.md O2).

The families ``time-offset`` and ``date-components`` are generated in the port oracle image from a
fixed input list and seeded draws (ci/oracles/orekit14/RefsysTime.java). Their data rows are pinned
by SHA-256 and row count in ``tests/vectors/orekit14-refsys.toml`` (ORK-004: "pinned by SHA-256 in
the vectors that use them"), so a regenerated corpus is a vector change the ratchet sees. These
tests check the pins, the layout and the row grammar. Whether ferroastro-refsys reproduces the
rows is the crate's own corpus test (ORK-007); no value is asserted here (AGENTS.md rule 1).
"""

from __future__ import annotations

import hashlib
import re
import tomllib
from pathlib import Path

import pytest

from oracles import common, orekit14_manifest

ROOT = Path(__file__).resolve().parents[2]
CORPUS_DIR = ROOT / "ci" / "corpus" / "orekit14"
VECTORS = ROOT / "tests" / "vectors" / "orekit14-refsys.toml"

COLUMNS = b"op,args,result"

# Per family: the vector id prefix and the closed set of operations its rows may use.
FAMILIES = {
    "time-offset": (
        "ORK-REFSYS-TIME-OFFSET",
        {
            "new", "from_double", "from_unit", "predicates", "negate", "to_double", "to_string",
            "rounded_time", "rounded_offset", "add", "subtract", "compare", "equals", "multiply",
            "divide", "sum", "linear", "parse",
        },
    ),
    "date-components": (
        "ORK-REFSYS-DATE-COMPONENTS",
        {
            "epoch", "ymd", "ymd_enum", "offset", "offset_from", "year_day", "week", "parse",
            "compare", "month_get", "month_parse",
        },
    ),
}  # fmt: skip

# A result is "ok:" followed by ';'-separated fields, or "err:" and an error kind (an Orekit or
# Hipparchus message name in upper snake case, or a Java exception class name).
RESULT = re.compile(r"ok:[^,\n]*|err:(?:[A-Z][A-Z0-9_]*|[A-Z][A-Za-z]*Exception)")
SHA_IN_SOURCE = re.compile(r"data rows SHA-256 ([0-9a-f]{64})")
RUNNER_IN_SOURCE = re.compile(r"runner commit ([0-9a-f]{40})")
IMAGE_IN_SOURCE = re.compile(r"image (sha256:[0-9a-f]{64})")


def vectors() -> dict[str, dict[str, object]]:
    """The refsys corpus vectors, by id."""
    doc = tomllib.loads(VECTORS.read_text(encoding="utf-8"))
    return {str(v["id"]): v for v in doc["vector"]}


def data_lines(family: str) -> list[bytes]:
    """The raw data lines of one family's corpus (column line first), checking the layout."""
    raw = (CORPUS_DIR / f"orekit14-{family}.csv").read_bytes()
    assert raw.endswith(b"\n")
    lines = raw[:-1].split(b"\n")
    start = lines.index(COLUMNS)
    assert all(line.startswith(b"#") for line in lines[:start])
    assert not any(line.startswith(b"#") or b"\r" in line for line in lines[start:])
    return lines[start:]


# Verifies: ORK-007, ORK-004
@pytest.mark.parametrize("family", sorted(FAMILIES))
def test_refsys_corpus_matches_its_vector_pins(family: str) -> None:
    prefix, _ = FAMILIES[family]
    v = vectors()
    rows = v[f"{prefix}-ROWS"]
    m = SHA_IN_SOURCE.search(str(rows["source"]))
    assert m is not None
    lines = data_lines(family)
    digest = hashlib.sha256(b"".join(line + b"\n" for line in lines)).hexdigest()
    assert digest == m.group(1)
    assert len(lines) - 1 == rows["value"]
    mismatches = v[f"{prefix}-MISMATCHES"]
    assert SHA_IN_SOURCE.search(str(mismatches["source"])).group(1) == m.group(1)  # type: ignore[union-attr]
    divergences = v[f"{prefix}-DIVERGENCES"]
    assert SHA_IN_SOURCE.search(str(divergences["source"])).group(1) == m.group(1)  # type: ignore[union-attr]


# Verifies: ORK-004
@pytest.mark.parametrize("family", sorted(FAMILIES))
def test_refsys_corpus_header_names_the_pinned_run(family: str) -> None:
    prefix, _ = FAMILIES[family]
    rows = vectors()[f"{prefix}-ROWS"]
    fields, _ = orekit14_manifest.header_fields(CORPUS_DIR / f"orekit14-{family}.csv")
    runner = RUNNER_IN_SOURCE.search(str(rows["source"]))
    image = IMAGE_IN_SOURCE.search(str(rows["source"]))
    assert runner is not None
    assert image is not None
    assert fields["runner-commit"] == runner.group(1)
    assert fields["image-digest"] == image.group(1)
    engine = rows["engine"]
    assert isinstance(engine, dict)
    assert image.group(1) in str(engine["settings"])
    assert str(rows["generated_by"]).endswith("@" + runner.group(1)[:7])


# Verifies: ORK-007
@pytest.mark.parametrize("family", sorted(FAMILIES))
def test_refsys_corpus_rows_follow_the_grammar(family: str) -> None:
    _, ops = FAMILIES[family]
    seen = set()
    for line in data_lines(family)[1:]:
        text = line.decode("utf-8")
        op, args, result = text.split(",", 2)
        assert op in ops, text
        assert "," not in args, text
        assert RESULT.fullmatch(result), text
        seen.add(op)
    assert seen == ops


# Verifies: ORK-004
@pytest.mark.parametrize("family", sorted(FAMILIES))
def test_refsys_corpus_header_builds_a_valid_manifest_entry(family: str, tmp_path: Path) -> None:
    path = CORPUS_DIR / f"orekit14-{family}.csv"
    fields, inputs = orekit14_manifest.header_fields(path)
    assert fields["family"] == family
    assert inputs == {}
    entry = orekit14_manifest.entry(path, 1.0, "test")
    assert entry.input_sha256 == {
        "RefsysTime.java": common.sha256_file(orekit14_manifest.RUNNER_DIR / "RefsysTime.java")
    }


def decoded_rows(family: str) -> list[tuple[str, list[str], str]]:
    """The rows of one family as (op, args, result), with string arguments decoded."""
    out = []
    for line in data_lines(family)[1:]:
        op, args, result = line.decode("utf-8").split(",", 2)
        fields = [
            bytes.fromhex(a[1:]).decode("utf-8") if a.startswith("s") else a
            for a in args.split(";")
        ]
        out.append((op, fields, result))
    return out


def has_non_ascii_digit(text: str) -> bool:
    """Whether ``text`` holds a decimal digit outside ASCII (Unicode category Nd)."""
    return any(c.isdecimal() and not c.isascii() for c in text)


# Edge rows the refuting checks asked for: each must stay in the corpus (deleting one fails here,
# even if the pins are moved with it). Values are the parse inputs, not expected results.
REQUIRED_PARSE_INPUTS = {
    "time-offset": [
        "9.223372036854775808e18",  # 19-digit significand that wraps to Long.MIN_VALUE
        "9.223372036854775807e18",
        "0.1234567890123456789e19",
        "12345678901234567890e-1",  # 20 significant digits, refused
        "00000000000000000000001",  # leading zeros count toward the 19-digit limit
        "18446744073709551616",  # 2^64: the accumulation wraps to a non-negative value
        "-1e-18",
        "-1e-19",
        "-0.0000000000000000009",
        "1e-37",
        "1e+-1",
        "+NaN",
        "+-1",
        chr(0x0661),
        chr(0x0663),
        chr(0xFF11),
        "1e" + chr(0x0663),
        "1." + chr(0x0663),
    ],
    "date-components": [
        "+2000-01-01",
        "2147483648-01-01",
        "12345-001",
        "-1-001",
        chr(0x0662) + "000-01-01",
    ],
}


# Verifies: ORK-007
@pytest.mark.parametrize("family", sorted(FAMILIES))
def test_refsys_corpus_keeps_the_required_edge_rows(family: str) -> None:
    rows = decoded_rows(family)
    parsed = {args[0] for op, args, _ in rows if op == "parse"}
    missing = [s for s in REQUIRED_PARSE_INPUTS[family] if s not in parsed]
    assert not missing, missing
    if family == "date-components":
        ops = {op for op, _, _ in rows}
        # both public constructors that take a reference epoch or a Month enum
        assert {"offset_from", "ymd_enum"} <= ops
        wrap = [r for op, args, r in rows if op == "offset_from" and args == ["MAX_EPOCH", "1"]]
        assert len(wrap) == 1
        assert wrap[0].startswith("ok:-5877490;3;3;"), wrap  # MAX_EPOCH + 1 wraps to MIN_EPOCH
        months = {chr(0x0663), chr(0x0661) + chr(0x0662), chr(0xFF15)}
        assert months <= {args[0] for op, args, _ in rows if op == "month_parse"}


# The operations whose string input the accepted divergence (Triage T-1) covers, per family.
DIVERGENT_OPS = {"time-offset": "parse", "date-components": "month_parse"}


# Verifies: ORK-007
@pytest.mark.parametrize("family", sorted(FAMILIES))
def test_refsys_divergence_and_mismatch_vectors_match_the_corpus(family: str) -> None:
    prefix, _ = FAMILIES[family]
    v = vectors()
    # Triage T-1: the rows where Orekit accepts a non-ASCII digit and returns a value
    divergent = [
        (args[0], result)
        for op, args, result in decoded_rows(family)
        if op == DIVERGENT_OPS[family] and has_non_ascii_digit(args[0]) and result.startswith("ok:")
    ]
    assert len(divergent) == v[f"{prefix}-DIVERGENCES"]["value"], divergent
    # the registered mismatch count is exactly zero, with no tolerance
    assert v[f"{prefix}-MISMATCHES"]["value"] == 0
    assert v[f"{prefix}-MISMATCHES"]["tolerance"] == {"abs": 0}
    assert v[f"{prefix}-DIVERGENCES"]["tolerance"] == {"abs": 0}
