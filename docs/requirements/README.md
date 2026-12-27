<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# FerroAstro requirements catalog

This directory holds FerroAstro's requirements: testable SHALL statements, each with an acceptance criterion and a source. They were consolidated from the strategy research journals in [`docs/strategy/journal/`](../strategy/journal/) (Journals #0–#6, 2026-10-14). All requirements start in `draft`. The decisions in Journal #6 (maintainer decisions) have already been applied.

- [OPEN-ITEMS.md](OPEN-ITEMS.md) lists every UNVERIFIED or secondary-source ([S]) item that still blocks a requirement.
- `TRACE.md` (requirement → tests → vector files → last CI run) is **generated** by `tools/trace.py`, which is built in milestone M0. Never edit it by hand (ORG-004).

## ID scheme

IDs have the form `<PREFIX>-NNN`. Each ID is unique and stable. **IDs are never renumbered or reused.** A requirement that is no longer wanted moves to `retired`. New requirements take the next free number in their prefix.

| Prefix | Meaning | Origin journal |
|---|---|---|
| `ORG` | Organization, governance, traceability, contribution policy | 05, revised by 06 |
| `STD` | Engineering standards: Rust, Python, SPDX/REUSE, commits, Actions | 05 |
| `PHY` | Physics truth data: expected values and tolerances for the Mercury ladder | 01 |
| `NUM` | Numerical methods: integrators, precision, precession estimator, EOMs, performance | 04 |
| `TST` | Test discipline and test-vector provenance (renamed from a colliding `NUM-` prefix) | 05 |
| `API` | Public library API: typed quantities, errors, examples | 05, revised by 06 |
| `AGT` | Agent-facing conventions: AGENTS.md, llms.txt, MCP output | 05 |
| `DEP` | Dependencies: crate reuse and dependency-graph licensing | 02 |
| `REF` | Reference implementations and ground-truth data (oracles) | 03 |
| `CI` | Oracle containers, goldens, job tiers, benchmarking | 03, revised by 06 |
| `LIC` | License isolation of GPL oracles and third-party sources | 03 |
| `ORK` | Orekit port lane (O-lane): licence-grant check, provenance, parity contracts, port oracle, data-family gate | ADR-0021 (not a journal) |
| `NEA` | Relativistic near-Earth-asteroid benchmark on MPC/Rubin data: selection, data policy, models, validation, X05, evidence | ADR-0022 (not a journal) |
| `CLK` | ISS clock-comparison viewer: proper-time clock model, per-term accuracy, ISS orbit pin, stations and link windows, Earth-orientation chain, viewer ABI, clean-room SGP4 | ADR-0023 (not a journal) |

## Requirement format

Each prefix file has an SPDX header, a scope paragraph, and one section per requirement:

````markdown
### PHY-004 — Rung GR-SCHW, analytic

```yaml
id: PHY-004
title: "…"
status: draft            # draft | approved | implemented | verified | retired
criticality: high        # high | medium | low
verification: test       # test | analysis | inspection | demonstration
statement: >-            # the SHALL text
  …
acceptance: >-           # concrete pass criterion, with numbers and tolerances
  …
source: >-               # journal file + primary citation
  …
parent: ORG-002          # parent requirement ID, or null
related: [PHY-005]       # cross-references (overlaps, dependencies)
notes: >-                # UNVERIFIED caveats, authority notes, revisions
  …
verified_by_gate: "ci/rust/cargo deny check"   # optional; see below
```
````

**`verified_by_gate` (optional 12th key).** `verified_by_gate: <workflow>/<job>[/<step>]` names the CI gate that enforces the requirement: `workflow` is a file stem under `.github/workflows/`, `job` a job id, and the optional `step` a step `name` or `id`. The key is **human-owned**: only a maintainer adds, changes or removes it (ORG-011 meta surface, #12). Per the ADR-0010 ruling of 2026-10-20, `trace.py --check` fails when the key appears on any requirement other than STD-001…011, TST-001, DEP-001/002/003/006 and ORG-008 (never PHY, NUM, REF or API), or when the named workflow, job or step does not exist. A `crit:high` requirement's gate counts as evidence only once it is a required check pinned to the default branch (#12); until then TRACE.md shows it as `gate (unpinned)` and it does not count toward moving the requirement past `draft`. `crit:medium` and `crit:low` gates count. TRACE.md lists gate evidence in its own section, apart from test evidence.

**Overlapping requirements.** Some streams state the same rule from different angles, for example PHY-012 and NUM-013, DEP-009 and LIC-004, REF-001 / LIC-003 / DEP-017, and DEP-007 and NUM-006. In each case both IDs are kept. They point at each other through `related:`, and the `notes:` field says which one is **AUTHORITATIVE** for which aspect. When two requirements disagree, the authoritative one wins until a maintainer reconciles them.

## Status lifecycle

```
draft → approved → implemented → verified → retired
```

| Status | Meaning | Who moves it |
|---|---|---|
| `draft` | Proposed. Wording, numbers or sources may still change. | Anyone, by PR |
| `approved` | Accepted by a maintainer. From this point `trace.py --check` requires at least one citing test when `verification: test`. | Maintainer approval: the `ratchet` check fails any `status` change until a maintainer approves the PR head (ORG-011, TST-006) |
| `implemented` | Code exists and the citing tests are present. | PR that adds the implementation |
| `verified` | The acceptance criterion passed in CI (or the inspection/analysis/demonstration record exists), with evidence linked from TRACE.md. | CI evidence plus maintainer |
| `retired` | No longer applies. The ID stays reserved and is never reused. | Maintainer, with a reason in `notes` |

## Criticality tailoring

FerroAstro is research software. Its classification follows the spirit of **NASA NPR 7150.2 Class D/E** ("basic science, engineering design, and research and technology software" / "design concept, research, technology, and general-purpose software") and of **ECSS-E-ST-40C / Q-ST-80C criticality-based tailoring**. **FerroAstro makes no claim of compliance with either standard.** Details are in [TAILORING.md](TAILORING.md) (ORG-007).

| Criticality | Applied to | What it demands |
|---|---|---|
| `high` | Physics correctness (every PHY rung, EOMs, estimator, constants, time scales, frames) and license/legal obligations (DEP license policy, LIC, DCO/CLA, SPDX) | Code implementing it needs a published-value test **and**, where an oracle exists, a reference-comparison test against an independent implementation. Two approving reviews on `crit:high` paths via CODEOWNERS. |
| `medium` | Infrastructure whose failure degrades evidence or reproducibility (CI tiers, oracles without unique coverage, diagnostics, API ergonomics) | At least one automated test or a recorded inspection. |
| `low` | Conveniences and documentation hygiene (mission doc, labels, llms.txt, stretch goals) | Inspection is enough. |

## How tests cite requirements

Tests name the requirement they verify in a doc comment or comment that `tools/trace.py` greps for:

```rust
/// Verifies: PHY-004
#[test]
fn gr_schwarzschild_analytic_rate() { /* loads vector MERC-GR-SCHW-ANALYTIC */ }
```

```python
# Verifies: PHY-016
def test_horizons_cross_check() -> None: ...
```

- Several IDs may be listed, comma-separated: `/// Verifies: PHY-010, NUM-015`.
- Test-vector files (`tests/vectors/*.toml`) also carry a `requirement = [...]` list (TST-002), which `trace.py` joins in.
- The form `// REQ: PHY-012` shown in Journal #5's TL;DR is **superseded** by `Verifies:`.
- CI fails when an `approved` requirement with `verification: test` has no citing test (and no counted `verified_by_gate` evidence, see above), or when a test cites an unknown ID (ORG-004).

## Traceability tooling

`TRACE.md` is generated by `tools/trace.py`, a ~150-line Python script run with `uv run` and built in **M0**. It parses the YAML blocks in this directory, greps `Verifies:` citations and vector `requirement` fields, and writes the requirement → tests → vectors → last-CI-run matrix. Per Journal #6, ADR-0010 (`docs/adr/0010-requirements-tooling.md`) evaluates **StrictDoc** and **OpenFastTrace** as replacements, revisited at **M2**.

## Summary

| Prefix | Count | File |
|---|---:|---|
| ORG | 11 | [ORG.md](ORG.md) |
| STD | 12 | [STD.md](STD.md) |
| PHY | 32 | [PHY.md](PHY.md) |
| NUM | 29 | [NUM.md](NUM.md) |
| TST | 6 | [TST.md](TST.md) |
| API | 4 | [API.md](API.md) |
| AGT | 4 | [AGT.md](AGT.md) |
| DEP | 17 | [DEP.md](DEP.md) |
| REF | 11 | [REF.md](REF.md) |
| CI | 10 | [CI.md](CI.md) |
| LIC | 5 | [LIC.md](LIC.md) |
| ORK | 9 | [ORK.md](ORK.md) |
| NEA | 6 | [NEA.md](NEA.md) |
| CLK | 8 | [CLK.md](CLK.md) |
| **Total** | **164** | |

Recounted 2026-12-13 from the YAML blocks of the prefix files (ADR-0019, PR #85): 137 requirements, and 141 after NUM-026…NUM-029 (ADR-0020, PR #84); the table above had stayed at 125 since ORG-011, TST-006, PHY-023 and PHY-024…PHY-027 were added. 147 after ORK-001…ORK-006 (ADR-0021 phase O0, 2026-12-18). 153 after NEA-001…NEA-006 (ADR-0022, 2026-12-21). 159 after CLK-001…CLK-006 (ADR-0023, 2026-12-25), 160 after CLK-007 and 161 after CLK-008 (2026-12-26). 164 after ORK-007…ORK-009 (ferroastro-refsys, first O2 unit, 2026-12-26).

Criticality split (recounted 2026-12-13, with NUM-026…NUM-029 at high by founder decision D-D): 92 high, 33 medium, 16 low. With ORK-001…ORK-006 (2026-12-18; five high, ORK-006 low): 97 high, 33 medium, 17 low. With NEA-001…NEA-006 (2026-12-21; four high, NEA-005 and NEA-006 medium): 101 high, 35 medium, 17 low. With CLK-001…CLK-008 (2026-12-25 and 2026-12-26; five high, three medium): 106 high, 38 medium, 17 low. With ORK-007…ORK-009 (2026-12-26; ORK-007 and ORK-008 high, ORK-009 medium): 108 high, 39 medium, 17 low. Earlier history of the split (API-004, the orbit viewer, proposed 2026-11-14 as a draft; PHY-020, the conformal-gravity comparison model, added 2026-11-14 as a high-criticality draft with ADR-0016; PHY-021, the Proper Time (Gill) comparison model, added 2026-11-15 as a high-criticality draft under ADR-0016 decision D6; PHY-022, the three-clock diagnostic, added 2026-11-15 as a medium-criticality draft).

Counts re-checked on 2026-10-20 after the build-evidence sync: unchanged (no requirement added, retired or re-rated; every status is still `draft`). Open items: 78 in total (OI-01…OI-78), 2 closed (OI-05, OI-23), 76 open; OI-73…OI-78 are new.

ADR-0016 (2026-11-14, #59): PHY-020 added (draft), API-004 and CI-002 notes record the planned viewer ABI v2 and `[forces.conformal]` table, and OI-79 (provenance of the conformal-gravity fit values γ0, γ\*, κ) is open. Open items now total 79 (OI-01…OI-79).

ADR-0016 decision D6 (2026-11-15, maintainer approval of the PPN (1/2, −1) run and the Proper Time dashboard row): PHY-021 added (draft), the Proper Time (Gill) comparison model, with the `forces.proper_time_kernel` switch (CI-002 notes) and viewer toggle bit 13 (API-004 notes). No new open item: its oracle is a closed form and it has no fit values.

Three-clock diagnostic (2026-11-15, maintainer approval relayed for relativistic-dynamics#88): PHY-022 added (draft), an opt-in diagnostic accumulating metric s, flat SR τ_SR and Gill τ_K along integrated orbits; its acceptance values are derived from the refereed rd#88 notes, not observations. No new open item.

Earth orientation (2026-12-13, ADR-0018, proposed): PHY-024…PHY-027 added (draft, high criticality): IAU 2006/2000A nutation and CIP/CIO, ERA and sidereal time with a typed UT1, polar motion and the typed GCRS ↔ ITRS chain, all ported from ERFA 2.0.1, and IERS EOP C04 ingestion from a pinned, never-committed file. They form the key list of the new milestone M7 Earth orientation, after the ladder (owner decision of 2026-12-13). Their bounds are pre-registered in a later vector PR, not here. Open items OI-82…OI-85 are new; open items now total 85 (OI-01…OI-85).

Lunar and tidal physics (2026-12-13, ADR-0019, proposed; PR #85): PHY-028…PHY-032 added (draft, high criticality): DE440 Earth zonals, lunar field, Earth pole and SRP; Earth tides on the Moon with time lags; integrated lunar libration with torques and lunar tidal distortion; provenance of the Earth and lunar constants; the M5 lunar residual report with an asserted ablation table. They are M5 key requirements (owner decision of 2026-12-13). OI-86…OI-90 are new.

ADR-0020 (2026-12-13, proposed): NUM-026…NUM-029 added (draft, high since the founder's decision D-D of 2026-12-13): FerroAstro's use of the ferro-fidelity ODE layer (adapter and DOP853 table move, orbit events, force-model Jacobians and the state-transition matrix, determinism). The generic solvers are ferro-fidelity's (its ADR-0012, NUM-030…NUM-033) by the founder's decision of 2026-12-13, which also put NUM-026…NUM-029 on M5's key list. Every acceptance band is to be measured and pre-registered; no new open item (the owner's questions are listed in the ADR). NUM-025's notes point to NUM-028. Counts in the table above were recounted from the YAML blocks on this date (the ORG, PHY and TST rows and the total were stale); after merging PHY-024…PHY-032 (ADR-0018, ADR-0019): 141 requirements, 92 high, 33 medium, 16 low.

## Journal #6 revisions applied

| ID | Change |
|---|---|
| ORG-008 | Revised: every commit carries a DCO `Signed-off-by:` checked in CI. Agent commits are signed off by the operating human or org. |
| ORG-010 | New: CLA drafted, counsel-reviewed, then enforced (deferred). |
| CI-008 | Refined: benchmarks run on one fixed GitHub paid larger-runner class and are compared only within the same run. |
| CI-010 | New: long jobs checkpoint and resume across the 6 h per-job limit. |
| API-001 | Fixed: home-grown newtypes generic over `Real`, no `uom` (ADR-0001), compile-fail tests via `trybuild`. |
| ORG-003/004 | Unchanged in substance. `trace.py` now, with an ADR evaluating StrictDoc/OpenFastTrace (revisited at M2). |

## Journal #9 (red-team review) revisions applied

Applied 2026-10-14. Open items raised by the review are in [OPEN-ITEMS.md](OPEN-ITEMS.md) (OI-72 and caveats on existing items).

| ID | Change |
|---|---|
| PHY-019 | New: rung N-AST asteroid differential, 0.0012 ± 0.0003 ″/cy (provisional protocol; blocked on OI-38, OI-24). |
| LIC-005 | New: a GPL oracle container never contains a FerroAstro build; exchange is files between separate jobs. |
| PHY-006, PHY-009, PHY-012, PHY-014, NUM-013, NUM-015, NUM-017 | Acceptance corrected (ratio test, per-unit coefficients, provisional protocol, J2-dependent expected value, absolute floor, labelled gauge exemptions). |
| DEP-002, DEP-003, DEP-008, DEP-009, DEP-015, LIC-001, LIC-002, LIC-004 | Licensing fixes: MPL only by exception, anise deferred to M5, rug scope, session clean-room rule, per-file ERFA notices, hash-pinned clarify entries, private GPL oracle images. |
| REF-003, PHY-016, PHY-017 | Criticality raised to high. |
| STD-005, STD-007 | MSRV wording aligned with ADR-0006; semver gating from M6. |

## Build-evidence sync 2026-10-20

Applied 2026-10-20 from the build branches `m0-foundation` and `m3-newtonian-nbody`. Evidence for every row is in `docs/strategy/IMPLEMENTATION-NOTES.md` on `m3-newtonian-nbody` (work packages WP1–WP18) and the file or test named in each requirement's `notes`. Maintainer decisions of 2026-10-20 (A–D) are applied. Statuses stay `draft`. No tolerance was loosened. Where an acceptance changed, the requirement's `notes` give the reason and the evidence.

| ID | Change | Evidence (WP) |
|---|---|---|
| REF-002, PHY-002 | OI-23 closed: header states are SSB-centred ICRF in au and au/day; the state part of REF-002 is no longer blocked. OI-05 closed (exact au). PHY-002/REF-002 now wait only on OI-04 (GMSDOT units). | WP11 check 1 (`ref002_header_initial_conditions_equal_de440_at_jdepoc`), WP16 check 3, WP1 review |
| PHY-012 | **Acceptance changed**: "report both" protocol; P-remove asserted, P-add reported (ADR-0014). Chosen after the results were known; PROVISIONAL until OI-38 is confirmed against the Park 2017 text, with a revert condition. Tolerance and expected values unchanged. | WP14 (`nightly_phy012.rs`), WP17 (four-tool P-add agreement), progress reviews after WP15/WP18 |
| NUM-013 | **Acceptance changed** for part (b), as PHY-012; cross-term sign convention must be labelled; no longer blocked on OI-38. | WP14, WP17, progress review after WP18 (R1) |
| PHY-019 | **Acceptance changed**: protocol as PHY-012, and the rung gates independently of OI-38 (protocol dependence ≈ 3e-6 ″/cy, 1% of ±0.0003). Tolerance unchanged. | WP15 (`nightly_phy013.rs`), progress review after WP15 (F9) |
| DEP-011 | **Acceptance changed**: until the M5 anise decision (OI-72), the ANISE comparison is replaced by DE440 ASCII coefficient identity, the geocentric-Moon check and a Horizons DE441 gross bound; the ANISE clause stays conditional on adoption. | WP10 |
| NUM-008 | **Acceptance tightened**: in the q-formulation the default 12-term series must match a double-double difference to ≤ 4 ε (4 terms leave 6.4e6 ε). | WP12 (U3) |
| NUM-014 | Acceptance names the reference plane (IAU 2006 J2000 ecliptic) and tolerances (1e-3 vs p_A, 1e-5 vs exact geometry); no longer blocked on OI-02 (p_A from the verified `p06e` port). | WP9 |
| NUM-006, NUM-010, DEP-010, DEP-012, REF-009, REF-011, NUM-009 | Acceptance clarified (benchmark band ±2 % PROVISIONAL; 1e-6 s is the location error and round-off is backend-dependent; time-scale tolerances stated; u² = 2⁻¹⁰⁶ named; REF-009 split into three evidenced parts; FerroAstro's own FA-E1201/FA-E1202 refusals; the < 2× bound applies to EIH Majors). | WP7, WP7, WP8, WP7, WP8/9/16, WP13, WP15 |
| REF-001, REF-003, REF-005, REF-006, REF-007, REF-008 | Notes: fetch tool, MANIFEST pins and testeph threshold; sb441-n373s (DE441) and the DE440-asteroid-IC gap; oracle packaging, goldens and post-measurement oracle changes (NEEDS HUMAN REVIEW). | WP10, WP15, WP16, WP17 |
| CI-001, CI-002, CI-004, CI-005, CI-006, CI-010 | Notes: local unpushed images with digest in each manifest; scenario schema, new switches/mode and per-tool integrator mapping; golden locations and local generation; `.fa-data` cache; drift-issue mechanism and incomplete nightly; resume tested in a new process. | WP16, WP13/15/17, WP16, WP10, WP17/18, WP13 |
| PHY-004, PHY-010, PHY-011, NUM-011, NUM-015, NUM-018, NUM-019, NUM-022 | Notes: μ convention (OI-77); default WGCCRE 2015 solar pole and J2 bodies (OI-76); OI-35 evidence pending sign-off; open NUM-011 decisions (OI-74); μ* re-read (OI-75); J2 reaction evidence; scaling not testable on a shared machine. | WP11/13, WP9/12, WP4, WP5, WP15, WP12, WP13 |
| DEP-009, LIC-004 | Notes: ERFA 2.0.1 source, naming without ERFA's `era` or SOFA's `iau` prefix, and the list of ported routines. | WP8, WP9 |
| TST-002, ORG-004 | Notes: the `blocked_by` vector field and its auto-gating rule; a proposal that `trace.py` accept CI-gate evidence (ADR-0010, pending judge review). | WP14, WP6 |

ADRs: new ADR-0014 (per-body contribution protocol); ADR-0004 revision (`blocked_by`, proposed); ADR-0010 proposal (CI-gate evidence). Strategy: ARCHITECTURE.md now lists the 21 crates that exist on the build branches and their layers; ROADMAP.md's M0 exit depends only on OI-04, and the M3 exit names the provisional protocol.

## Sign-offs 2026-10-21

Applied 2026-10-21 from the maintainer sign-offs in [Journal #12](https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280) and the [maintainer rulings on #13](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/13#issuecomment-6306750993). The sign-offs are the maintainer's; the evidence checklists were prepared by an agent. Statuses stay `draft`. No tolerance was changed.

| ID | Change | Evidence |
|---|---|---|
| NUM-020 | Notes: maintainer sign-off of the EIH transcription (pinned `m4-eih` `78d5a4c7`, checklist rows 0–17, DE430 p. 12 / DE440 p. 5 with PDF sha256s); decisions D1–D3. OI-33 closed. The issue-per-UNVERIFIED-item clause is not covered. | Journal #12 |
| PHY-014, NUM-009 | **Statement changed** (D1): the 1PN EIH acceleration is evaluated for every moving body, the Moon, asteroids and KBOs included, with sums over all bodies (DE430 p. 12, DE440 p. 5). Supersedes the Majors-only EIH. NUM-009's tiering now governs the Newtonian interactions only; its < 2× cost bound must be re-measured (number unchanged). | Journal #12; #13 ruling |
| PHY-011, NUM-019 | OI-35 closed: R3b = DE440 §3.4 Eqs. 37–39 = INPOP21a Eq. 1; Park 2017 Eq. 2 is the rate check. Stale "INPOP21a could not be retrieved" / "UNVERIFIED" text removed. NUM-019 **statement**: LT on every non-Sun body, Major and Minor, with the Sun's reaction on by default. | Journal #12 |
| NUM-018 | **Statement and acceptance changed** (OI-75 closed): ephemeris-mode barycentring uses Σ μ* r = 0 and Σ(μ̇* r + μ* v) = 0 (DE430 Eq. 3; Subbotin 2023 Eq. 5), required in ephemeris mode, optional elsewhere. The note endorsing the neglect of dμ*/dt is withdrawn (DE430 pp. 5–6: DE405 drifted ~0.5 m/century). µm acceptance kept (build evidence 2.92 µm / 40 yr DD, `m5-performance`). | Journal #12 |
| NUM-023 | Notes: blocks M3 and #13; must pass with an asserting test at ≥ 5e7 steps, not a known-failure guard. Added to the ROADMAP M3 exit criterion. | #13 ruling |
| REF-007 | Notes: the Stage A Swiftest widening (1 km → 60 km) was rejected; no WHM step meets 1 km for every body, so stage A runs at dt = 1/16 d with 2 km (maintainer decision 2026-11-08). | #13 rulings |
| OI-38 | Not ticked here: P-remove confirmed by the maintainer; the item closes in #13 together with the `provisional`-field removal (ADR-0004). | Journal #12 |

ADRs: ADR-0004's 2026-10-21 revision (`provisional` field) is no longer marked proposed; it was accepted when #28 merged.

## Milestone-audit decisions 2026-11-22

Applied 2026-11-22 from the maintainer's decisions on the milestone audit of `main` at `e86984d` (decision record: issue #70). These are the first requirements to leave `draft`. The evidence for each status is in the requirement's `notes` (test, vectors and CI run). The status changes and the NUM-012 statement change need the maintainer's approval of the PR head (`ratchet`, TST-006). No acceptance text, value or tolerance was changed.

| ID | Change | Evidence |
|---|---|---|
| PHY-004…011, NUM-003, NUM-012, NUM-016, NUM-017, NUM-019 | As applied on 2026-11-22: status `draft` → `verified` (13 requirements, all on M2's key list). Superseded in part on 2026-11-23 (next section): NUM-003 was returned to `implemented`, so 12 of these are `verified` now, and the three limits were ruled on. | Citing tests passed in `ci` run 45030787159 on `main` at `e86984d` (PR tier, `FA_REQUIRE_DATA=1`); for NUM-003 and NUM-019 also the scheduled data-tier run 43900563234 at `28d0fe0`; NUM-016 by inspection record. Three carry disclosed limits, recorded in their notes, which the maintainer rules on when approving the head: **NUM-003**, three nightly tests that cite it are registered known failures (`ci/nightly-known-failures.toml`: observed order 0.685 in f64 and 11.79 in double-double against 16.25 ± 2.25, compensation gain 1.98 against ≥ 3); they concern the statement's "order 16" and "round-off-aware" clauses, not the acceptance text, and the passing order and compensation checks are post hoc. **NUM-019**, the full N-body contribution vector is asserted only in the nightly tier, which has not run in CI, and a data-tier test citing it carries the recorded E10 failure. **NUM-012**, the spread is reported for five of the eight single-body rungs and for no N-body rung. |
| NUM-015 | Status `draft` → `implemented`, not `verified`: OI-37 (citation for the inclined-orbit J₂ rates) is open and blocks its inclined J₂ oracle. Acceptance text unchanged, although its "BLOCKED by OI-35" is out of date (OI-35 closed 2026-10-21). | NUM-015 notes |
| NUM-012 | **Statement and title changed**: the per-orbit mean-ellipse estimator, never built, is dropped. The implemented estimators stay. The spread table is published in [`docs/validation/num012-estimator-spread.md`](../validation/num012-estimator-spread.md), measured 2026-11-22 with the code of `main` at `e86984d` (the table first recorded on 2026-10-15 is superseded there). | NUM-012 notes |
| ORG-002, STD-007, STD-011 | Moved from M0's key list to M6's. Statuses stay `draft`. | ROADMAP "Key-list changes" |
| NUM-001 | The ≥ 10⁹-step Brouwer clause is an M5 item (deferred in #34 on 2026-11-08); the rest stays in M1. Acceptance text unchanged; status stays `draft`. | NUM-001 notes; #34 |

M2 has not exited ([ROADMAP](../strategy/ROADMAP.md), "Milestone status"). The state as of 2026-11-23 is at the end of the next section.

## Milestone-audit decisions 2026-11-23

Applied 2026-11-23 from the maintainer's decisions, taken by questionnaire, on the three disclosed limits of the previous section and on the M2 exit (decision record: issue #70). The NUM-003 status change and the API-003 statement change need the maintainer's approval of the PR head (`ratchet`, TST-006). No acceptance text, value or tolerance was changed.

| ID | Change | Evidence |
|---|---|---|
| NUM-003 | Status held at `implemented`, not `verified` (against `main`: `draft` → `implemented`). Its statement promises a "round-off-aware implementation", and the one test that measures that, `nightly_irk16_compensation_gain_pre_registered` (vector `IRK16-COMPENSATION-GAIN-MIN`), misses its pre-registered bound (gain 1.98 against ≥ 3). New OI-80 blocks it. The three known failures were reproduced on 2026-11-22/23 in a local nightly-tier run of `main` at `e86984d` (local run, not CI evidence). | NUM-003 notes; OI-80 |
| NUM-019, NUM-012 | Stay `verified`, with their limits stated in the notes: NUM-019's acceptance vector is asserted only in the nightly tier, not in per-PR CI; NUM-012's validation page covers five of the eight single-body rungs. New OI-81 qualifies both. | NUM-019 and NUM-012 notes; OI-81 |
| NUM-001 | No change: the milestone split of 2026-11-22 stays recorded as a note. | NUM-001 notes |
| API-003 | **Statement changed**: split into clause (a), every implemented rung has an example that runs in CI (M2), and clause (b), every public function has a doctest (M6; CI reports 0 of 864, report-only). One requirement with two clauses, as for NUM-001; no new ID. API-003 is on M2's key list for clause (a) and on M6's for clause (b). An earlier revision of this branch moved the whole requirement to M6 as a decision of 2026-11-22; that was not decided. Title, acceptance text and status (`draft`) unchanged. | API-003 notes; ROADMAP "Key-list changes" |
| PHY-020, PHY-021, PHY-022 | Put on the "Later" key list; they were on none. Statuses stay `draft`. | ROADMAP "Key-list changes" |

Open items now total 81 (OI-01…OI-81); OI-80 and OI-81 are new.

State after both sets of decisions: 12 requirements are `verified` (PHY-004…011, NUM-012, NUM-016, NUM-017, NUM-019), 2 are `implemented` (NUM-003, NUM-015), and every other requirement is `draft`. M2 has 15 key requirements and has not exited: NUM-015 (OI-37) and NUM-003 (OI-80) are `implemented`, and API-003 is `draft`, with no status ruling yet on its clause (a).
