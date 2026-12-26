# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Tests of the proposed NEA selection rule (ADR-0022 B2, NEA-001); synthetic rows only."""

from __future__ import annotations

import pytest

import nea_select as ns

FIELDS = list(ns.QUERY_FIELDS)
ARC_20_YEARS_DAYS = 7305.0  # lint: allow-literal(20 Julian years in days, the rule)
ARC_JUST_BELOW = "7304"  # lint: allow-literal(one day below the 20-year arc)
ARC_EXACT = "7305"  # lint: allow-literal(exactly the 20-year arc)


def _row(  # noqa: PLR0913
    pdes: str,
    *,
    q: str = "0.2",
    e: str = "0.8",
    arc: str | None = "10000",
    n_obs: int = 500,
    n_del: int | None = None,
    n_dop: int | None = None,
    a2: str | None = "-1e-14",
    name: str | None = None,
) -> list[object]:
    values: dict[str, object] = dict.fromkeys(FIELDS)
    values.update(
        pdes=pdes,
        full_name=f"  {pdes} Test" if name is None else name,
        q=q,
        e=e,
        a="1.0",
        i="10",
        data_arc=arc,
        n_obs_used=n_obs,
        n_del_obs_used=n_del,
        n_dop_obs_used=n_dop,
        A2=a2,
        condition_code="0",
    )
    return [values[f] for f in FIELDS]


def _select(*rows: list[object]) -> list[str]:
    return [c.pdes for c in ns.select(ns.parse({"fields": FIELDS, "data": list(rows)}))]


# Verifies: NEA-001
def test_each_threshold_excludes() -> None:
    assert _select(_row("1")) == ["1"]
    assert _select(_row("1", q="0.35")) == []  # q < 0.35, strict
    assert _select(_row("1", e="0.6")) == []  # e > 0.6, strict
    assert _select(_row("1", arc=str(ns.ARC_MIN_DAYS - 1))) == []
    assert _select(_row("1", arc=str(ns.ARC_MIN_DAYS))) == ["1"]  # arc >= 20 y
    assert _select(_row("1", arc=None)) == []
    assert _select(_row("1", a2=None)) == []  # A2 not listed (JSON null)
    assert _select(_row("1", a2="")) == []  # A2 not listed (empty field, as SBDB may return it)
    # The 20-year threshold pinned literally, independent of the constant (365.25-day years).
    assert ns.ARC_MIN_DAYS == ARC_20_YEARS_DAYS
    assert _select(_row("1", arc=ARC_JUST_BELOW)) == []
    assert _select(_row("1", arc=ARC_EXACT)) == ["1"]


# Verifies: NEA-001
def test_radar_does_not_count_as_optical() -> None:
    assert _select(_row("1", n_obs=200)) == ["1"]
    assert _select(_row("1", n_obs=205, n_del=3, n_dop=3)) == []
    assert (
        ns.parse({"fields": FIELDS, "data": [_row("1", n_obs=205, n_del=3, n_dop=3)]})[0].n_optical
        == 199
    )


# Verifies: NEA-001
def test_longest_arc_first_and_cap() -> None:
    rows = [_row(str(k), arc=str(ns.ARC_MIN_DAYS + 1 + k)) for k in range(40)]
    got = _select(*rows)
    assert len(got) == ns.CAP
    assert got[0] == "39"
    assert got[-1] == "10"


# Verifies: NEA-001
def test_missing_field_fails_closed() -> None:
    with pytest.raises(ValueError, match="lacks fields"):
        ns.parse({"fields": FIELDS[:-1], "data": []})


# Verifies: NEA-001
def test_equal_arcs_tie_break_on_designation_text() -> None:
    # Equal arcs sort by the designation string, ascending: not by name, not numerically.
    rows = [
        _row("34", arc="9000", name="A first by name"),
        _row("12", arc="9000", name="Z last by name"),
        _row("5", arc="9000", name="M"),
    ]
    assert _select(*rows) == ["12", "34", "5"]


# Verifies: NEA-001
def test_short_row_fails_closed() -> None:
    # A ragged SBDB row (fewer values than fields) is an error, not a silently truncated row.
    with pytest.raises(ValueError, match=r"shorter|longer|argument"):
        ns.parse({"fields": FIELDS, "data": [_row("1")[:-1]]})
