# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Default-suite checks of the AIAA 2006-6753 SGP4 verification tables (CLK-007, ADR-0023 s. 2).

The two golden tables are transcribed from Appendices D and E of the pinned PDF by
``tools/goldens/sgp4_aiaa2006.py``; the PDF is never committed. These tests need no PDF. They check
that the committed tables are the ones the vectors in ``tests/vectors/sgp4.toml`` pin, that their
counts match the registered counts, that every in-scope TLE line is well formed and passes its
printed checksum, and that every in-scope result block follows the time grid its TLE requests.
They check the registration only: no SGP4 code exists yet.
"""

from __future__ import annotations

import csv
import hashlib
import importlib.util
import sys
import tomllib
from pathlib import Path
from types import ModuleType

from oracles.compare_goldens import data_lines

ROOT = Path(__file__).resolve().parents[2]


def _load_tool() -> ModuleType:
    path = ROOT / "tools" / "goldens" / "sgp4_aiaa2006.py"
    spec = importlib.util.spec_from_file_location("sgp4_aiaa2006", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules["sgp4_aiaa2006"] = module  # dataclasses resolve their module by name
    spec.loader.exec_module(module)
    return module


TOOL = _load_tool()
DEEP_SPACE_PERIOD_MIN: float = TOOL.DEEP_SPACE_PERIOD_MIN
MINUTES_PER_DAY: float = TOOL.MINUTES_PER_DAY
TLE_LENGTH: int = TOOL.TLE_LENGTH
checksum = TOOL.checksum
GOLDENS = ROOT / "tests" / "goldens"
TLE = "sgp4-aiaa2006-tle.csv"
ROWS = "sgp4-aiaa2006-tcppver.csv"
VECTORS = ROOT / "tests" / "vectors" / "sgp4.toml"
#: Rounding slack when stepping the minutes-from-epoch grid (a grid check, not a physical bound).
GRID_SLACK_MIN = 1e-6  # lint: allow-literal(grid-stepping slack in minutes, structural)


def table(name: str) -> list[dict[str, str]]:
    return list(csv.DictReader(data_lines(GOLDENS / name)))


def vectors() -> dict[str, dict[str, object]]:
    doc = tomllib.loads(VECTORS.read_text(encoding="utf-8"))
    return {str(v["id"]): v for v in doc["vector"]}


def count(vid: str) -> int:
    return int(str(vectors()[vid]["value"]))


# Verifies: CLK-007, TST-003
def test_every_vector_pins_the_table_its_source_names_first() -> None:
    shas = {n: hashlib.sha256((GOLDENS / n).read_bytes()).hexdigest() for n in (TLE, ROWS)}
    vecs = vectors()
    assert vecs
    for vid, vec in vecs.items():
        source = str(vec["source"])
        name = next(n for n in (TLE, ROWS) if source.startswith(f"tests/goldens/{n}"))
        assert vec["notes"] == f"golden table sha256 {shas[name]}", vid


# Verifies: CLK-007, TST-003
def test_table_counts_match_the_registered_counts() -> None:
    tles, rows = table(TLE), table(ROWS)
    for name, n in ((TLE, len(tles)), (ROWS, len(rows))):
        assert f"# rows: {n}\n" in (GOLDENS / name).read_text(encoding="utf-8"), name
    assert len(tles) == count("SGP4-AIAA2006-TLE-CASES")
    near = [t for t in tles if t["in_scope"] == "true"]
    deep = [t for t in tles if t["in_scope"] == "false"]
    assert len(near) + len(deep) == len(tles)
    assert len(near) == count("SGP4-AIAA2006-NEAR-EARTH-CASES")
    assert len(deep) == count("SGP4-AIAA2006-DEEP-SPACE-CASES-OUT-OF-SCOPE")
    assert len(rows) == count("SGP4-AIAA2006-TCPPVER-NEAR-ROWS")
    assert [int(t["case"]) for t in tles] == list(range(1, len(tles) + 1))


# Verifies: CLK-007
def test_tle_lines_are_well_formed_and_scope_follows_the_period() -> None:
    for t in table(TLE):
        l1, l2 = t["line1"], t["line2"]
        assert len(l1) == TLE_LENGTH, t["case"]
        assert len(l2) == TLE_LENGTH, t["case"]
        assert l1.startswith("1 "), t["case"]
        assert l2.startswith("2 "), t["case"]
        assert int(l1[2:7]) == int(l2[2:7]) == int(t["satnum"]), t["case"]
        period = MINUTES_PER_DAY / float(l2[52:63])
        branch = "deep" if period >= DEEP_SPACE_PERIOD_MIN else "near"
        assert t["branch"] == branch, t["case"]
        assert t["in_scope"] == ("true" if branch == "near" else "false"), t["case"]
        if branch == "near":
            assert checksum(l1) == int(l1[68]), (t["case"], l1)
            assert checksum(l2) == int(l2[68]), (t["case"], l2)


# Verifies: CLK-007
def test_each_in_scope_block_follows_its_requested_grid() -> None:
    rows = table(ROWS)
    vecs = vectors()
    near = [t for t in table(TLE) if t["in_scope"] == "true"]
    assert {r["case"] for r in rows} == {t["case"] for t in near}
    for t in near:
        block = [r for r in rows if r["case"] == t["case"]]
        assert all(r["satnum"] == t["satnum"] for r in block)
        start, stop, step = (float(t[k]) for k in ("start_min", "stop_min", "step_min"))
        grid, m = [], start
        while m <= stop + GRID_SLACK_MIN:
            grid.append(m)
            m += step
        if grid[0] != 0:
            grid.insert(0, 0.0)
        mfe = [float(r["mfe_min"]) for r in block]
        assert len(mfe) <= len(grid), t["case"]
        assert all(abs(a - b) < GRID_SLACK_MIN for a, b in zip(mfe, grid, strict=False))
        assert block[0]["year"] == "", t["case"]
        assert all(r["year"] != "" for r in block[1:]), t["case"]
        sat = int(t["satnum"])
        for comp in ("POS", "VEL"):
            vec = vecs[f"SGP4-AIAA2006-{sat:05d}-{comp}-MAX-DIFF"]
            assert f"over its {len(block)} rows" in str(vec["quantity"])
