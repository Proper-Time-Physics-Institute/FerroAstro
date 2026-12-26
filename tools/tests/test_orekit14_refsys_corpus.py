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


# Verifies: ORK-004
def test_input_none_cannot_be_combined_with_inputs(tmp_path: Path) -> None:
    src = (CORPUS_DIR / "orekit14-time-offset.csv").read_text(encoding="utf-8")
    bad = src.replace("# input: none\n", "# input: none\n# input: x.dat sha256 " + "0" * 64 + "\n")
    path = tmp_path / "orekit14-time-offset.csv"
    path.write_text(bad, encoding="utf-8")
    with pytest.raises(common.SetupError, match="together with input lines"):
        orekit14_manifest.header_fields(path)


# Verifies: ORK-004
def test_input_free_family_needs_input_none(tmp_path: Path) -> None:
    src = (CORPUS_DIR / "orekit14-date-components.csv").read_text(encoding="utf-8")
    path = tmp_path / "orekit14-date-components.csv"
    path.write_text(src.replace("# input: none\n", ""), encoding="utf-8")
    with pytest.raises(common.SetupError, match="needs 'input: none'"):
        orekit14_manifest.header_fields(path)


# Verifies: ORK-004
def test_input_none_cannot_be_repeated(tmp_path: Path) -> None:
    src = (CORPUS_DIR / "orekit14-time-offset.csv").read_text(encoding="utf-8")
    path = tmp_path / "orekit14-time-offset.csv"
    path.write_text(
        src.replace("# input: none\n", "# input: none\n# input: none\n"), encoding="utf-8"
    )
    with pytest.raises(common.SetupError, match="'input: none' repeated"):
        orekit14_manifest.header_fields(path)
