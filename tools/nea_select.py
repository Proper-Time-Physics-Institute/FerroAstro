# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Apply the proposed NEA benchmark selection rule to an SBDB query response (ADR-0022 B2, NEA-001).

The input is the JSON body returned by the JPL SBDB Query API (``sbdb_query.api``) for the query
recorded in ``docs/strategy/NEA-OBJECT-SELECTION-PROPOSAL.md``. The response itself is never
committed: JPL redistribution terms are an open item (tests/data/MANIFEST.toml), so the file lives
outside the repository and is passed by path.

The rule and its 26-object list were approved by the founder on 2026-12-24. The designations and
the SBDB values the rule reads (from a ``full-prec=true`` query) are to become the pre-registered
vector file of NEA-001, with a test that re-applies this function to them; until then the rule is
tested on synthetic rows only (tools/tests/test_nea_select.py).

Usage: ``uv run python nea_select.py <sbdb_query_response.json>``
"""

from __future__ import annotations

import json
import sys
from dataclasses import dataclass
from pathlib import Path

# Thresholds of the proposed rule (ADR-0022 "Object selection", plan section 3).
Q_MAX_AU = 0.35
E_MIN = 0.6
ARC_MIN_DAYS = 20 * 365.25
OPTICAL_MIN = 200
CAP = 30

QUERY_FIELDS = (
    "pdes",
    "full_name",
    "q",
    "e",
    "a",
    "i",
    "data_arc",
    "n_obs_used",
    "n_del_obs_used",
    "n_dop_obs_used",
    "first_obs",
    "last_obs",
    "A1",
    "A2",
    "A3",
    "DT",
    "condition_code",
)


@dataclass(frozen=True)
class Candidate:
    """The SBDB values the rule reads for one object."""

    pdes: str
    full_name: str
    q: float
    e: float
    data_arc_days: float
    n_obs_used: int
    n_radar: int
    a2: str | None

    @property
    def n_optical(self) -> int:
        """SBDB's ``n_obs_used`` counts all types; optical = all minus delay and Doppler radar."""
        return self.n_obs_used - self.n_radar


def _opt_int(value: object) -> int:
    return 0 if value is None or value == "" else int(str(value))


def parse(response: dict[str, object]) -> list[Candidate]:
    """Turn an SBDB query response into candidates. Fails on a missing field."""
    fields = response["fields"]
    data = response["data"]
    if not isinstance(fields, list) or not isinstance(data, list):
        raise ValueError("SBDB response has no fields/data lists")
    missing = [f for f in QUERY_FIELDS if f not in fields]
    if missing:
        raise ValueError(f"SBDB response lacks fields {missing}")
    out = []
    for raw in data:
        row = dict(zip(fields, raw, strict=True))
        arc = row["data_arc"]
        out.append(
            Candidate(
                pdes=str(row["pdes"]),
                full_name=str(row["full_name"]).strip(),
                q=float(str(row["q"])),
                e=float(str(row["e"])),
                data_arc_days=float(str(arc)) if arc not in (None, "") else 0.0,
                n_obs_used=_opt_int(row["n_obs_used"]),
                n_radar=_opt_int(row["n_del_obs_used"]) + _opt_int(row["n_dop_obs_used"]),
                a2=None if row["A2"] in (None, "") else str(row["A2"]),
            )
        )
    return out


def select(candidates: list[Candidate]) -> list[Candidate]:
    """Apply the proposed rule: q, e, arc, optical count, A2 listed; longest arc first, capped.

    The X05 criterion ranks only (D-4 uses every observatory), so it never changes the list and
    is not applied here; it is counted from the per-object MPC observation snapshots.
    """
    kept = [
        c
        for c in candidates
        if c.q < Q_MAX_AU
        and c.e > E_MIN
        and c.data_arc_days >= ARC_MIN_DAYS
        and c.n_optical >= OPTICAL_MIN
        and c.a2 is not None
    ]
    kept.sort(key=lambda c: (-c.data_arc_days, c.pdes))
    return kept[:CAP]


def main(argv: list[str]) -> int:
    """Print the selected objects of the SBDB response named on the command line."""
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    response = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
    for c in select(parse(response)):
        arc_years = c.data_arc_days / 365.25
        print(f"{c.pdes}\t{c.full_name}\tq={c.q}\te={c.e}", end="")
        print(f"\tarc={arc_years:.1f}y\topt={c.n_optical}\tA2={c.a2}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
