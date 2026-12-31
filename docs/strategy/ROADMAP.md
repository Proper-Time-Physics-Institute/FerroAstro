<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Roadmap

Milestones follow the Mercury ladder ([MISSION.md](MISSION.md)). The **implementation order differs from
the presentation order**: the single-body relativistic rungs are cheap and come first, which gives an early
working 42.98″/cy demonstration. Every milestone exits only when its listed requirements are `verified`
in [`docs/requirements/TRACE.md`](../requirements/README.md).

| Milestone | Scope | Key requirements | Exit criterion |
|---|---|---|---|
| **M0 Foundations** | Cargo workspace; CI (fmt, clippy, nextest, doc, deny, ruff, mypy, reuse, DCO, trace); test-vector schema; `tools/trace.py`; constants loader for DE440 `header.440`; AGENTS.md | STD-001…006, STD-008…010, STD-012, TST-001…005, DEP-001…004, DEP-014…016, ORG-001, ORG-003…009, PHY-002/003, REF-002, AGT-001 | All gates green on `main`; DE440 constants are loaded from the header, never typed by hand. The PHY-002/REF-002 exit has no open-item dependency left: OI-04 (GMSDOT units) moved to M5 on 2026-10-20. OI-23 (header.440 CENTER/units) and OI-05 (exact au) were closed on 2026-10-20 |
| **M1 Core types & two-body** | `Real` trait (f64, double-double); newtypes for quantities, `Epoch<Scale>`, `State<Frame, Center>`; time scales (hifitime plus an ERFA-port subset); IAS15; analytic Kepler | API-001/002, DEP-007…010, DEP-012, LIC-004, NUM-001 (Kepler and Kozai tests; its ≥ 10⁹-step clause is in M5), NUM-006, NUM-010, NUM-023, REF-009 | Rung 1: Sun+Mercury precession below 1e-6″/cy over 1000 yr (PHY-001); Brouwer-law slopes (NUM-023) |
| **M2 Relativistic single-body rungs** | Force models SR-Kepler, Schwarzschild PPN(β,γ), J2, Lense–Thirring; analytic oracles; precession estimators (LRL, osculating, perihelion timing); first CLI report | PHY-004…011, NUM-003, NUM-012, NUM-015…017, NUM-019, API-003 (clause (a): an example per implemented rung, run in CI) | Rungs 4–7 reproduce 7.1634 / 50.144 & 35.817 (gauge-labelled) / 42.98 / 0.0286 / −0.0020″/cy within tolerance; `ferroastro ladder --rungs single-body` report |
| **M3 Newtonian N-body ladder** | Planets + Moon (geocentric) + asteroids (tiered); Park-2017 estimator and mean-orbit frame; differential-run harness; oracle containers (REBOUND, Swiftest, Mercury6, Orekit); goldens with manifests | PHY-012/013/015, NUM-004, NUM-008/009/011/013/014, NUM-023, REF-004…008/011, CI-001…006, CI-009, LIC-001…003, LIC-005 | Per-planet contributions within ±0.005″/cy of Park 2017 under the provisional P-remove protocol, with P-add reported (ADR-0014; reverts if OI-38 says P-add); first published speed table vs references; NUM-023 Brouwer-law slopes pass with an asserting test at ≥ 5e7 steps, not a known-failure guard (blocks M3 and #13; [maintainer ruling 2026-10-21](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/13#issuecomment-6306750993)) |
| **M4 Full 1PN EIH N-body** | EIH with PPN β,γ; Sun-only 1PN rung; relativistic SSB; J2 & LT for all bodies; REBOUNDx `gr_full` oracle; MCP server alpha | PHY-014, PHY-019, NUM-005, NUM-018, NUM-020, REF-003, REF-010, DEP-013, AGT-004 | Total 575.3093 ± 0.005″/cy in the Park frame with DE440 J2 (Park 575.3100 shifted by the −0.0007 J2 offset); analytic β/γ scaling (PHY-006) |
| **M5 DE440 reproduction** | ABM13 + mixed double-double ephemeris mode; solar mass loss GM☉(t) with the GMSDOT convention fitted against de440.bsp (OI-04); DE440 initial conditions from the header and `sb441-n373`; SPK type-2 reader generic over `Real`; checkpointed long runs on the local machine; the ODE layer and STM of NUM-026…029, which depend on ferro-fidelity ROADMAP step 10 (added 2026-12-13) | NUM-001 (≥ 10⁹-step Brouwer clause only, [#34](https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/34)), NUM-002, NUM-007, NUM-021/022/024, NUM-026…029, PHY-023, PHY-028…032, DEP-011, REF-001, CI-007/008/010; `anise` adopt-or-not decision (OI-72) | Residuals vs `de440.bsp` over 1550–2650 published; wall time vs Subbotin et al. 2023 reference |
| **M6 Showcase & 0.x release** | WASM demo; full CLI report; MCP server beta; Horizons cross-check; equinox-referred historical comparison; Python bindings for tooling | PHY-016/017, DEP-005/006, DEP-017, ORG-002, ORG-010, AGT-002/003, STD-007, STD-011, API-003 (clause (b) only: a doctest per public function; threshold to be set here) | Public demo and report; `cargo semver-checks` gating; THIRD_PARTY_LICENSES in every artifact |
| **M7 Earth orientation** | Owner decision of 2026-12-13 (ADR-0018): its own milestone, scheduled after the ladder milestones M0–M6 and outside the ladder. **Pulled forward 2026-12-26:** the ISS clock-comparison viewer (ADR-0023) depends on it, and the founder chose "Port M7 first" (decision V-6), so M7 now precedes the CLK sub-steps that use Earth orientation. IAU 2006/2000A Earth orientation ported from ERFA 2.0.1 (nutation, CIP/CIO and s, ERA, GMST/GST, polar motion, the CIO-based GCRS ↔ ITRS chain with the equinox-based route as a cross-check); a typed `Ut1` and typed `Gcrs`/`Cirs`/`Tirs`/`Itrs`; IERS EOP C04 ingestion from a dated snapshot in the CI cache, pinned by SHA-256 and never committed (DEP-017). **Entry:** the vector PR (t_erfa_c values, pyerfa 2.0.1.5 golden with synthetic EOP inputs, and every bound of PHY-024…027) is merged before any port code. It landed as two PRs (TST-004): #88 (t_erfa_c vectors, self-consistency and EOP bounds, generator) and #89 (the pyerfa goldens and the `PYERFA-*` parity rows); the entry is met only with both merged, and port work waits on #89. Not part of M5 unless the DE440 Earth-figure and tide work needs the nutated pole (ADR-0018 open question; ADR-0019, #85) | PHY-024, PHY-025, PHY-026, PHY-027 | Every ported routine reproduces its `t_erfa_c.c` values and the pyerfa 2.0.1.5 golden within its pre-registered bound in f64 and double-double; the CIO and equinox routes agree; EOP ingestion passes its synthetic and data-tier checks; PHY-024…027 `verified` |
| **Later** | Proper-time integration along trajectories (dτ/dt, clocks: GPS, Galileo 5/6, GP-A); multi-millennia DE441-span runs; Taylor/AD integrator (NUM-025); observational fitting | PHY-020, PHY-021 (comparison models, ADR-0016), PHY-022 (three-clock diagnostic; source: relativistic-dynamics PR #89 and the relativistic-dynamics#88 notes) | Scoped by future ADRs |

## Key-list changes

Maintainer decisions of 2026-11-22 and 2026-11-23, taken after the milestone audit of `main` at `e86984d`
(decision record: issue #70), of 2026-12-06 (PHY-023), of 2026-12-13 (M7, PR #83; PHY-028…032 on M5, ADR-0019) and the founder's of 2026-12-13 (NUM-026…NUM-029). For M0–M6 only the
**Key requirements** column changed, except that on 2026-12-13 M5's scope cell gained the ferro-fidelity step-10 dependency of NUM-026…029; their exit criteria are as before. M7 is a new milestone outside the ladder.

| Requirement | Was in | Now in | Why |
|---|---|---|---|
| ORG-002 (flagship ladder) | M0 | M6 | Its acceptance is a whole-ladder property: every PHY rung requirement verified by a test, with no uncovered PHY requirement in TRACE.md. The last rungs to land are M6's (PHY-016, and PHY-017, which waits on OI-01 and OI-02), so M6 is the first milestone that can meet it. |
| STD-007 (`cargo-semver-checks`) | M0, and "gating" in M6 | M6 | The check compares the public API "against the last release", and the first release is M6's. Its acceptance already makes the check required from M6. The advisory run before M6 stays in the requirement text; it is no longer an M0 exit condition. |
| STD-011 (Conventional Commits, release-please) | M0 | M6 | The PR-title lint exists (`pr-title.yml`). The other half, release PRs and the CHANGELOG from release-please or an ADR-chosen alternative, is release machinery, which belongs to the 0.x release. |
| NUM-001, ≥ 10⁹-step Brouwer clause | M1 | M5 | The maintainer deferred this clause on 2026-11-08 ([#34](https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/34)): the f64 energy error sits at its evaluation floor, so the check must be redesigned, and it runs for about two hours. The rest of NUM-001 (the integrator, and the Kepler and Kozai tests) stays in M1. |
| API-003, clause (b): every public function has a doctest | M2 | M6 | Decided 2026-11-23 (issue #70); the statement was amended into two clauses. Clause (b) is far from met: CI reports 0 of 864, report-only, and the threshold is to be set at M6. Clause (a), every implemented rung has an example that runs in CI, stays in M2 with API-003. |
| PHY-020, PHY-021, PHY-022 (conformal-gravity and Proper Time (Gill) comparison models; three-clock diagnostic) | no key list | Later | Decided 2026-11-23. All three are "never in the ladder" by their own titles (PHY-020 and PHY-021 under ADR-0016; PHY-022 is not from that ADR, its `source:` is relativistic-dynamics PR #89 and the relativistic-dynamics#88 notes), so no ladder milestone M0–M6 can list them without making its exit depend on them, while "Later" is the row whose scope is proper time and clocks (GPS, Galileo 5/6) and work scoped by its own ADR. Statuses stay `draft`; the listing says where they are tracked, not when their code lands (it is already on `main`). |
| PHY-023 (opt-in time-varying solar GM under the inferred DE440 GMSDOT convention) | no key list | M5 | Decided 2026-12-06: M5's scope already names solar mass loss GM☉(t) with the GMSDOT convention fitted against de440.bsp (OI-04), and PHY-023 is the requirement under which that term is built and checked (merged in PR #72). Status (`draft`), statement and acceptance unchanged. |
| NUM-026…NUM-029 (FerroAstro's use of the ferro-fidelity ODE layer, force-model Jacobians and the state-transition matrix) | — (new requirements) | M5 | Decided 2026-12-13 by the founder (questionnaire on #84, ADR-0020 D-B). The generic solvers they rest on are ferro-fidelity's (its ADR-0012, ROADMAP step 10), so M5's exit depends on that ferro-fidelity step. Statuses `draft`; criticality `high` (founder decision D-D, 2026-12-13). |
| PHY-024, PHY-025, PHY-026, PHY-027 (Earth orientation) | no key list | M7 | Decided 2026-12-13 (founder questionnaire, PR #83): Earth orientation becomes its own milestone, M7, after the ladder (ADR-0018 section 6). No ladder requirement needs it. Statuses stay `draft`. |
| PHY-028…PHY-032 (DE440 Earth and lunar gravity fields, Earth tides on the Moon, integrated lunar libration, constants provenance, lunar residual report) | no key list | M5 | Owner decision of 2026-12-13 (founder questionnaire, ADR-0019 Q1): the DE440 Earth–Moon model of ADR-0019 is a precondition for M5's exit, because "reproduce DE440 from its header initial conditions" (MISSION rung 9) needs the geocentric Moon, and Earth inherits about 1/82 of a geocentric-Moon error. Statuses stay `draft`; the M5 exit criterion text is unchanged. |

NUM-012 stays in M2. Its statement no longer names the per-orbit mean-ellipse estimator, which was never
built (same decision; see the NUM-012 notes).

## Milestone status

No milestone has exited yet.

- **M2: not exited.** The exit criterion is met: every rung value is asserted by a test that passed in CI
  on `main` at `e86984d` (`ci` run 45030787159, 2026-11-22), and so is the
  `ferroastro ladder --rungs single-body` report. The tests are `phy007_sr_a.rs`, `phy008_sr_b.rs`,
  `phy005_gr_schw.rs`, `phy010_j2.rs` and `phy011_lt.rs` in `crates/ferroastro-ladder/tests/`, and
  `crates/ferroastro-cli/tests/cli_report.rs`. Twelve of the fifteen key requirements are `verified`
  (fifteen since API-003 returned to this key list on 2026-11-23).
  **What remains** (maintainer decision of 2026-11-23, decision record: issue #70): two key
  requirements are `implemented`, not `verified`, and one is `draft`.
  - NUM-015: its acceptance is blocked by OI-37 (the citation for the inclined-orbit J₂ rates), which is
    still open.
  - NUM-003: its statement promises a "round-off-aware implementation", and the one test that measures
    that (`nightly_irk16_compensation_gain_pre_registered`, vector `IRK16-COMPENSATION-GAIN-MIN`) misses its
    pre-registered bound (gain 1.98 against ≥ 3). OI-80 blocks it: resolve the shortfall, and replace or
    retire the two pre-registered order tests whose design cannot measure the order. These three tests are
    registered known failures in `ci/nightly-known-failures.toml`.
  - API-003: `draft`. Only its clause (a), an example per implemented rung that runs in CI, is M2 content.
    No open item blocks it: the ten tests of `crates/ferroastro-ladder/tests/api003_examples.rs` passed in
    the same CI run, and the maintainer has not yet ruled on its status. Those tests cover the single-body
    rungs and PHY-001, PHY-004, PHY-006 and PHY-009; the implemented N-body rungs (PHY-012 onward) have no
    example, so clause (a) as worded is not fully met.

  M2 exits when OI-37 and OI-80 are closed, NUM-015 and NUM-003 are `verified`, and the maintainer has
  ruled on API-003's clause (a). The status lifecycle has no per-clause status, so how that ruling is
  recorded while clause (b) waits for M6 is part of it.
  **Stated limits among the twelve** (same decision: both requirements stay `verified`, with the limit in
  the requirement's notes and OI-81 open to remove it; OI-81 qualifies them and does not block the exit):
  - NUM-019: the J₂ and LT contributions are asserted in CI for a two-body N-body run and for a single
    body. Its acceptance vector, the full N-body contribution under EIH, is asserted only in the nightly
    tier, not in per-PR CI.
  - NUM-012: the cross-estimator spread is reported for five of the eight single-body rungs.

### M7 sub-steps

M7 lands as six port PRs after its entry PRs (#88, #89), each small enough to review on its own and
each closing the parts of PHY-024…027 it names. The ERFA routines are those of ADR-0018 section 1. IAU
1976/1980 (`gmst82` among them) is out of scope by ADR-0018 section 1, and IAU 2000B by OI-82. Every step reproduces its
`t_erfa_c.c` values and its pyerfa golden columns in f64 and double-double, and updates NOTICE,
PORTING.md and PARITY-CONTRACT.md.

1. **ERA and GMST** (`era00`, `gmst06`; PHY-025 (a), (b) in part). Neither needs the nutation series.
   Raw two-part UT1/TT functions in `ferroastro-erfa`; the typed `Epoch<Ut1>` API comes in step 6.
2. **Fundamental arguments and nutation** (the 14 `fa*03`, `nut00a`, `nut06a`; PHY-024 in part). The
   `nut00a` series tables are generated from the pinned ERFA source by a script under `tools/`.
3. **NPB matrix, CIO locator and the equinox route** (`numat`, `num06a`, `pn06`, `pn06a`, `pnm06a`,
   `bpn2xy`, `s06` with its generated table, `eors`, `eo06a`, `ee06a`, `gst06`, `gst06a`; PHY-024,
   PHY-025 (a)–(c), with the `ERFA-GST-ERA-EO-MAX` self-consistency check).
4. **CIP X, Y and GCRS → CIRS** (`xy06` with its generated table, `xys06a`, `c2ixys`, `c2i06a`;
   PHY-024, including `PYERFA-C2IXYS-DXDY-MAX-DIFF` with the celestial pole offsets).
5. **Polar motion and the terrestrial chain** (`sp00`, `pom00`, `c2tcio`, `c2teqx`, `c2t06a` and the
   helpers they call; PHY-026 (a)–(c), the CIO route against the equinox route within
   `ERFA-C2T-CIO-EQX-MAX`).
6. **Typed UT1, frames and EOP** (the `Ut1` marker, typed `Gcrs`/`Cirs`/`Tirs`/`Itrs` rotations in
   `ferroastro-frames`, the `ferroastro-eop` crate with C04 parsing, UT1 − TAI interpolation and
   `FA-Exxxx` refusals, the data-tier test on the pinned C04 snapshot; PHY-025 (d), (e), PHY-026 (d),
   (e), PHY-027). It may split into a typed-API PR and an EOP PR if review needs it.

Status (2026-12-29): steps 1 and 2 merged (#116, #122); step 3 implemented, not yet merged
(`eraCr` needs no port: the matrix type is `Copy`); steps 4–6 not started.

## Cross-cutting tracks

- **Open items**: every UNVERIFIED or secondary-source value is tracked in
  [`docs/requirements/OPEN-ITEMS.md`](../requirements/OPEN-ITEMS.md). None may serve as a test oracle until
  it is closed (PHY-018, NUM-020).
- **Legal**: draft the CLA for counsel review (ORG-010). The JPL DE, SOFA/`sofars` and NAIF redistribution terms are
  deferred until before the first release (see [OPEN-ITEMS](../requirements/OPEN-ITEMS.md)).
- **Orekit port lane (O-lane)**: a parallel lane outside the Mercury ladder ([ADR-0021](../adr/0021-orekit-port.md),
  accepted 2026-12-18; phases O0–O13 in [OREKIT-PORT-PLAN.md](OREKIT-PORT-PLAN.md)). No milestone above
  waits on it. **O0 (governance and oracle): exited** 2026-12-25 on the merge of FA #108 (founder decision
  2026-12-24: the local host run of record is the exit evidence; OREKIT-PORT-PLAN.md O0). It registered the
  `ORK` requirements, the `ci/oracles/orekit14` image, the licence-grant check, the name-mapping index, the
  attribution-test template, the USNO pins, the smoke corpus and the opt-in `oracle: orekit14` entry. No port
  crate exists yet; O2 waits on ferro-fidelity interpolation (ADR-0019, step 13).
- **Relativistic NEA benchmark**: a separately scoped program outside the Mercury ladder
  ([ADR-0022](../adr/0022-relativistic-nea-benchmark.md), proposed 2026-12-21; founder decisions D-1…D-7;
  requirements NEA-001…NEA-006; sub-steps B0–B9 in [NEA-BENCHMARK-PLAN.md](NEA-BENCHMARK-PLAN.md)). It runs
  in parallel with ferro-fidelity's remaining steps at lower priority, and no milestone above waits on it.
- **ISS clock-comparison viewer**: a separately scoped program outside the Mercury ladder
  ([ADR-0023](../adr/0023-iss-clock-comparison-viewer.md), proposed 2026-12-25 on the founder's request of
  that day; decisions V-1…V-9, W-1…W-3, X-1, X-2, Y-1…Y-4 and Z-1…Z-3 of 2026-12-25 and 2026-12-26; requirements CLK-001…CLK-008; sub-steps C0–C8 in the
  ADR). It shows the proper time of a clock on the ISS against a ground clock over the ACES/ELT laser link in a
  local three.js page served by a Rust app in the private relativistic-dynamics repository (founder decisions Y-1…Y-3). FerroAstro supplies the physics (a clean-room SGP4, gmst82, the M7 chain, the fit to a one-day SGP4 arc, and the clock and link terms); each run of the app fetches its own CelesTrak TLE. The app is Apache-2.0 with a small CI workflow; its station feature waits on the C3 ILRS terms check. It **depends on M7** (founder decision V-6 "Port M7 first",
  2026-12-26): CLK work that uses Earth orientation waits for M7's exit. No ladder milestone waits on it.
  **C2 part a** (2026-12-28): AIAA 2006-6753 Rev 3 pinned by SHA-256 with its reading note
  (`docs/validation/sgp4-reading-note.md`; Appendices D and E only), the near-Earth verification
  cases registered in `tests/vectors/sgp4.toml` (deep-space cases out of scope), and `gmst82` ported
  with its `t_erfa_c.c` value. **C2 part b** (2026-12-30, #127): the `ferroastro-sgp4` crate, near-Earth
  SGP4 from Spacetrack Report No. 3's equations, phased to four cases (founder decision 2026-12-30,
  "Phase it: 4 cases first"): catalogue numbers 5, 6251, 29238 and 88888 match every Appendix E row
  within 1×10⁻⁶ km and 2×10⁻⁹ km/s. The other five near-Earth cases (22312, 28057, 28350, 28872, 29141)
  and the published error conditions wait on the open items of the ADR-0023 amendment of 2026-12-30
  (low-eccentricity drag guard, error and decay thresholds and codes, option 'a'). They are not
  refused: 28057 and 29141 return states outside tolerance (ADR-0023 amendment, table). Left for later
  parts of C2: those deferred cases, and the entry checks of the ELT cone half-angle, the elevation
  masks and the title of source [13].
- **ferro-fidelity crates**: `ferro-fidelity-real` since ADR-0017 and, since 2026-12-23, `ferro-fidelity-fft` for the
  Park-2017 frequency search (ferro-fidelity ROADMAP 8.5; founder decision 2026-12-21), both pinned at one
  ferro-fidelity commit (ADR-0017 amendment). `ferro-fidelity-ode`, `-lsq` and `-dual` are not yet used
  (ADR-0020's adapter is planned).
- **Proper time** is the long-term research thread. Time-scale correctness (TT/TDB/TCB/TCG) is built from
  M1 onward so that the proper-time milestone needs no rework.
