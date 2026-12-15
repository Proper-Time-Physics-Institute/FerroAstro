# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
# Verifies: DEP-009, TST-002
"""Checks for the t_erfa_c.c vector extractor on a synthetic C fixture (no ERFA file needed)."""

from __future__ import annotations

import hashlib
import importlib.util
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest

TOOLS = Path(__file__).resolve().parent.parent

# A synthetic stand-in for two t_erfa_c.c test functions; the numbers are fixture text only.
FIXTURE = """\
static void t_foo(int *status)
/*
**  Test eraFoo function.  vvd(not, a, call) inside a comment is ignored.
*/
{
   double x, r[3][3];


   eraFoo(2400000.5, 53736.0, &x, r);

   vvd(x, -0.12345e-5, 1e-13,
       "eraFoo", "x", status);
   vvd(r[0][1], 0.5, 0, "eraFoo", "12", status);

}

static void t_bar(int *status)
/*
*/
{
   vvd(eraBar(0.80), 5.25, 1e-12, "eraBar", "", status);
}
"""


def load() -> ModuleType:
    spec = importlib.util.spec_from_file_location(
        "erfa_t_erfa_c_vectors", TOOLS / "erfa_t_erfa_c_vectors.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module  # dataclasses resolve their module by name
    spec.loader.exec_module(module)
    return module


# Verifies: DEP-009
def test_checks_copy_value_and_tolerance_text_verbatim_with_line_numbers() -> None:
    mod = load()
    foo = mod.checks(FIXTURE, "foo")
    assert [c.vector_id for c in foo] == ["ERFA-T-FOO-X", "ERFA-T-FOO-12"]
    assert [c.expected for c in foo] == ["-0.12345e-5", "0.5"]
    assert [c.tolerance for c in foo] == ["1e-13", "0"]
    assert [c.unit for c in foo] == ["rad", "1"]
    assert foo[0].call == "eraFoo(2400000.5, 53736.0, &x, r)"
    lines = FIXTURE.splitlines()
    assert lines[foo[0].line - 1].strip().startswith("vvd(x,")
    assert lines[foo[1].line - 1].strip().startswith("vvd(r[0][1],")
    (bar,) = mod.checks(FIXTURE, "bar")
    assert bar.vector_id == "ERFA-T-BAR-VALUE"
    assert bar.expr == "eraBar(0.80)"


# Verifies: DEP-009
def test_missing_routine_and_non_literal_values_are_refused() -> None:
    mod = load()
    with pytest.raises(ValueError, match="not found"):
        mod.checks(FIXTURE, "baz")
    bad = FIXTURE.replace("0.5, 0,", "half, 0,")
    with pytest.raises(ValueError, match="non-literal"):
        mod.checks(bad, "foo")


# Verifies: DEP-009, TST-002
def test_output_is_schema_shaped_toml_and_sha_is_checked(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    mod = load()
    src = tmp_path / "t_erfa_c.c"
    src.write_text(FIXTURE, encoding="utf-8")
    common = [
        "--routines",
        "foo",
        "bar",
        "--requirement",
        "DEP-009",
        "--citation",
        "fixture citation",
        "--retrieved",
        "2026-12-13",
        "--generated-by",
        "fixture:t_erfa_c.c@0123456789abcdef",
        "--verified-by",
        "fixture",
    ]
    assert mod.main([str(src), "--expect-sha256", "0" * 64, *common]) == 1
    sha = hashlib.sha256(FIXTURE.encode()).hexdigest()
    assert mod.main([str(src), "--expect-sha256", sha, *common]) == 0
    data = tomllib.loads("schema_version = 1\n" + capsys.readouterr().out)
    ids = [v["id"] for v in data["vector"]]
    assert ids == ["ERFA-T-FOO-X", "ERFA-T-FOO-12", "ERFA-T-BAR-VALUE"]
    first = data["vector"][0]
    assert first["value"] == "-0.12345e-5"
    assert first["tolerance"] == {"abs": float("1e-13")}
    assert first["kind"] == "computed-reference"
    assert "line 11" in first["source"]
