# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
# Verifies: REF-009, TST-003
"""Default-suite checks of the committed M7 pyerfa goldens against their pins (no pyerfa needed).

The oracles drift job regenerates the goldens in the ERFA image; these tests run in every PR so a
truncated or edited golden fails before that job does. Two pins exist per file:

* the file SHA-256 (``sha256sum`` of the whole file), carried in ``notes`` of every
  ``tests/vectors/earth-orientation.toml`` row whose ``source`` names the file;
* the data-rows SHA-256: SHA-256 of the column line and the data rows (every line not starting
  with ``#``), joined by ``\\n`` with no trailing newline, as ``tools/oracles/compare_goldens.py``
  (``digest``) prints it. It is unchanged by a regeneration, whose header lines differ.
"""

from __future__ import annotations

import hashlib
import itertools
import tomllib
from pathlib import Path

from oracles.compare_goldens import data_lines, digest

ROOT = Path(__file__).resolve().parents[2]
GOLDENS = ROOT / "tests" / "goldens"
VECTORS = ROOT / "tests" / "vectors" / "earth-orientation.toml"

#: Structural pins of PR #89: data rows per file and the data-rows SHA-256 (definition above).
PINS = {
    "erfa-earth-pyerfa.csv": (
        103,
        "c82d5637c8caa4b128bf710ccace12857f7a8ca8f000ae22a85af001551121f1",
    ),
    "erfa-ut1-pyerfa.csv": (
        238,
        "c599ed8ed14604ba6dc948c4811f820d457b33572665250055f87e9f76671ef0",
    ),
}
#: Generator grid (tools/goldens/erfa_earth.py): 1800-2200 every 4 years, then J2000.0 and the
#: t_erfa_c epoch. Structural, not physical.
GRID_EPOCHS, STEP_YEARS = 101, 4
DAYS_PER_YEAR = 365.25  # lint: allow-literal(Julian year, structural grid check)


# Verifies: REF-009, TST-003
def test_golden_data_rows_match_their_pinned_count_and_digest() -> None:
    for name, (rows, data_sha) in PINS.items():
        lines = data_lines(GOLDENS / name)
        text = (GOLDENS / name).read_text(encoding="utf-8")
        assert len(lines) - 1 == rows, name
        assert f"# rows: {rows}\n" in text, name
        assert [int(r.split(",", 1)[0]) for r in lines[1:]] == list(range(rows)), name
        assert digest(lines) == data_sha, name


# Verifies: REF-009, TST-003
def test_every_parity_row_pins_the_committed_file_sha256() -> None:
    doc = tomllib.loads(VECTORS.read_text(encoding="utf-8"))
    seen = set()
    for name in PINS:
        file_sha = hashlib.sha256((GOLDENS / name).read_bytes()).hexdigest()
        rows = [v for v in doc["vector"] if v.get("source", "").startswith(f"tests/goldens/{name}")]
        assert rows, name
        for row in rows:
            assert row["notes"] == f"golden table sha256 {file_sha}", row["id"]
            seen.add(row["id"])
    parity = {v["id"] for v in doc["vector"] if v["id"].startswith("PYERFA-")}
    assert parity <= seen


# Verifies: REF-009, PHY-024
def test_earth_golden_epochs_step_four_years() -> None:
    lines = data_lines(GOLDENS / "erfa-earth-pyerfa.csv")
    col = lines[0].split(",").index("tt1")
    tt1 = [float(r.split(",")[col]) for r in lines[1:]]
    grid = tt1[:GRID_EPOCHS]
    # Month and day vary per row, so consecutive grid epochs are 4 years apart to within a year.
    steps = [(b - a) / DAYS_PER_YEAR for a, b in itertools.pairwise(grid)]
    assert all(STEP_YEARS - 1 < s < STEP_YEARS + 1 for s in steps)
    span = (grid[-1] - grid[0]) / DAYS_PER_YEAR
    assert (GRID_EPOCHS - 1) * STEP_YEARS - 1 < span < (GRID_EPOCHS - 1) * STEP_YEARS + 1
