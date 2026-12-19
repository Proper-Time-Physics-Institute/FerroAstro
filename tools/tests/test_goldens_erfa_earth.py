# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
# Verifies: REF-009, TST-003
"""Checks for the pyerfa Earth-orientation golden generator (needs the `goldens` group)."""

from __future__ import annotations

import importlib.util
import math
from pathlib import Path
from types import ModuleType

import pytest

TOOLS = Path(__file__).resolve().parent.parent


def load() -> ModuleType:
    pytest.importorskip("erfa")
    spec = importlib.util.spec_from_file_location("erfa_earth", TOOLS / "goldens" / "erfa_earth.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def data_rows(path: Path) -> list[str]:
    return [line for line in path.read_text(encoding="utf-8").splitlines() if line[:1] != "#"]


#: Generator dimensions of the committed goldens (PR #88/#89): 101 grid epochs 1800-2200 every
#: 4 years plus J2000.0 and the t_erfa_c epoch, and 238 UTC instants. Structural, not physical.
EARTH_ROWS, UT1_ROWS, GRID_EPOCHS = 103, 238, 101
FIRST_YEAR, LAST_YEAR, STEP_YEARS = 1800, 2200, 4  # lint: allow-literal(structural generator grid)


# Verifies: REF-009, PHY-024, PHY-025
def test_generator_dimensions_are_pinned() -> None:
    mod = load()
    assert (mod.FIRST_YEAR, mod.LAST_YEAR, mod.STEP_YEARS) == (FIRST_YEAR, LAST_YEAR, STEP_YEARS)
    eps = list(mod.epochs())
    assert len(eps) == EARTH_ROWS
    years = [int(mod.erfa.jd2cal(tt1, tt2)[0]) for _, tt1, tt2 in eps[:GRID_EPOCHS]]
    assert years == list(range(FIRST_YEAR, LAST_YEAR + 1, STEP_YEARS))
    assert len(list(mod.utc_instants())) == UT1_ROWS


# Verifies: REF-009, TST-003, TST-005
def test_generated_data_rows_equal_the_committed_goldens(tmp_path: Path) -> None:
    mod = load()
    assert mod.main(["--out-dir", str(tmp_path)]) == 0
    for name in ("erfa-earth-pyerfa.csv", "erfa-ut1-pyerfa.csv"):
        committed = data_rows(mod.ROOT / "tests" / "goldens" / name)
        assert data_rows(tmp_path / name) == committed, name


# Verifies: REF-009, PHY-024
def test_epochs_span_first_to_last_year_plus_j2000_and_t_erfa_c_date() -> None:
    mod = load()
    eps = list(mod.epochs())
    years = [int(mod.erfa.jd2cal(tt1, tt2)[0]) for _, tt1, tt2 in eps]
    assert min(years) == mod.FIRST_YEAR
    assert max(years) == mod.LAST_YEAR
    assert [k for k, _, _ in eps] == list(range(len(eps)))
    assert (mod.J2000_JD, 0.0) in [(a, b) for _, a, b in eps]
    assert (mod.MJD_ZERO + mod.T_ERFA_C_MJD, 0.0) in [(a, b) for _, a, b in eps]
    assert all(0.0 <= tt2 < 1.0 for _, _, tt2 in eps)


# Verifies: PHY-026
def test_synthetic_eop_is_deterministic_and_within_its_stated_amplitudes() -> None:
    mod = load()
    pm = mod.XP_YP_AMPLITUDE_ARCSEC * mod.erfa.DAS2R
    cpo = mod.DX_DY_AMPLITUDE_ARCSEC * mod.erfa.DAS2R
    for k in range(len(list(mod.epochs()))):
        e = mod.synthetic_eop(k)
        assert e == mod.synthetic_eop(k)
        assert math.hypot(e.xp, e.yp) <= pm + 4 * math.ulp(pm)
        assert abs(e.dx) <= cpo
        assert abs(e.dy) <= cpo
        assert abs(e.dut1_s) <= mod.DUT1_AMPLITUDE_S
        assert abs(e.tt_minus_ut1_s - mod.TT_UT1_MID_S) <= mod.TT_UT1_HALF_RANGE_S


# Verifies: PHY-025, REF-009
def test_utc_instants_cover_every_leap_second_from_1972_to_the_last() -> None:
    mod = load()
    inst = list(mod.utc_instants())
    leaps = [
        (int(r["year"]), int(r["month"]))
        for r in mod.erfa.leap_seconds.get()
        if (int(r["year"]), int(r["month"])) > (mod.FIRST_UTC_YEAR, 1)
    ]
    assert leaps[-1] == mod.LAST_LEAP
    for year, month in leaps:
        d0, d1 = mod.erfa.cal2jd(year, month, 1)
        boundary = float(d0) + float(d1)
        assert (boundary, 0.0) in inst
        assert any(u1 == boundary - 1.0 for u1, _ in inst)
    years = [int(mod.erfa.jd2cal(u1, u2)[0]) for u1, u2 in inst]
    assert min(years) == mod.FIRST_UTC_YEAR
    assert max(years) == mod.LAST_LEAP[0]


# Verifies: TST-003
def test_header_records_generator_engine_pin_and_synthetic_eop(tmp_path: Path) -> None:
    mod = load()
    assert mod.main(["--out-dir", str(tmp_path)]) == 0
    for name, columns in (
        ("erfa-earth-pyerfa.csv", mod.EARTH_COLUMNS),
        ("erfa-ut1-pyerfa.csv", mod.UT1_COLUMNS),
    ):
        text = (tmp_path / name).read_text(encoding="utf-8")
        assert "generated_by: tools/goldens/erfa_earth.py@" in text
        assert f"engine: pyerfa {mod.PYERFA_PIN} (ERFA 2.0.1, SOFA 20231011)" in text
        assert "SYNTHETIC" in text
        assert "no IERS data" in text
        rows = data_rows(tmp_path / name)
        assert rows[0] == ",".join(columns)
        assert all(len(r.split(",")) == len(columns) for r in rows)
        assert f"# rows: {len(rows) - 1}" in text


# Verifies: TST-003, TST-005
def test_data_rows_are_reproducible(tmp_path: Path) -> None:
    mod = load()
    mod.main(["--out-dir", str(tmp_path / "a")])
    mod.main(["--out-dir", str(tmp_path / "b")])
    for name in ("erfa-earth-pyerfa.csv", "erfa-ut1-pyerfa.csv"):
        assert data_rows(tmp_path / "a" / name) == data_rows(tmp_path / "b" / name)


# Verifies: REF-009
def test_refuses_any_pyerfa_but_the_pin(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    mod = load()
    monkeypatch.setattr(mod.erfa, "__version__", "0.0.0")
    with pytest.raises(SystemExit, match="pinned"):
        mod.main(["--out-dir", str(tmp_path)])
