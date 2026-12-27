# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""The CLK error-model vectors equal their closed forms (ADR-0023 step C1)."""

from __future__ import annotations

import copy
from typing import Any

import clk_error_model as cem


def _rows() -> dict[str, dict[str, Any]]:
    return cem.load_rows()


# Verifies: CLK-001, CLK-002, CLK-008
def test_every_analytic_row_equals_its_closed_form() -> None:
    assert cem.check(_rows()) == []
    assert cem.main(["--check"]) == 0


# Verifies: CLK-001, CLK-002, CLK-008
def test_row_and_closed_form_counts() -> None:
    rows = [r for r in _rows().values() if str(r["id"]).startswith("CLK-")]
    assert len(rows) == 101
    assert len(cem.FORMS) == 62
    assert sum(1 for r in rows if str(r["id"]).startswith("CLK-LIT-")) == 6
    assert sum(1 for r in rows if r["kind"] == "measured") == 4


# Verifies: CLK-001
def test_gps_and_galileo_cross_checks_reproduce_phy022() -> None:
    assert cem.CROSS_CHECKS["CLK-GPS-ROT-FIRST-ORDER"] == "PHY022-GPS-ROT-S"
    assert cem.CROSS_CHECKS["CLK-GPS-REST-FIRST-ORDER"] == "PHY022-GPS-REST-S"
    assert cem.CROSS_CHECKS["CLK-GALILEO56-ECC-AMP"] == "PHY022-GALILEO56-PERIODIC-S"
    rows = _rows()
    i = cem.inputs(rows)
    for vid, ref in cem.CROSS_CHECKS.items():
        assert abs(cem.FORMS[vid](i) - cem._f(rows[ref]["value"])) <= cem.tolerance(rows[ref])


# Verifies: CLK-001
def test_negative_control_a_changed_value_is_caught() -> None:
    rows = copy.deepcopy(_rows())
    rows["CLK-ISS-NET-TT-RATE"]["value"] *= 2
    problems = cem.check(rows)
    assert len(problems) == 1
    assert problems[0].startswith("CLK-ISS-NET-TT-RATE: committed ")


# Verifies: CLK-001
def test_negative_control_a_changed_input_breaks_the_cross_checks() -> None:
    rows = copy.deepcopy(_rows())
    rows["PHY022-R-GROUND"]["value"] += 1
    problems = cem.check(rows)
    assert any(p.startswith("CLK-GPS-ROT-FIRST-ORDER:") for p in problems)
    assert any(p.startswith("CLK-GPS-REST-FIRST-ORDER:") for p in problems)


# Verifies: CLK-002
def test_negative_control_a_row_without_closed_form_is_reported() -> None:
    rows = copy.deepcopy(_rows())
    extra = dict(rows["CLK-LINK-SAGNAC-LOW"])
    extra["id"] = "CLK-LINK-EXTRA"
    rows["CLK-LINK-EXTRA"] = extra
    assert "CLK-LINK-EXTRA: analytic row without a closed form here" in cem.check(rows)


# Verifies: CLK-002
def test_satellite_motion_cancels_and_sagnac_is_the_net_asymmetry() -> None:
    rows = _rows()
    assert rows["CLK-LINK-SAT-MOTION-NET"]["value"] == 0.0
    gross = cem._f(rows["CLK-LINK-SAT-MOTION-GROSS"]["value"])
    net_tol = cem.tolerance(rows["CLK-LINK-SAT-MOTION-NET"])
    assert net_tol < gross / 10**4
