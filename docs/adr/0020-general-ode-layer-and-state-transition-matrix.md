---
status: proposed
date: 2026-12-13
decision-makers: founder (placement and milestone, 2026-12-13, questionnaire on #84); maintainer (the rest, open)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# FerroAstro use of the ferro-fidelity ODE layer and the state-transition matrix

Related: ferro-fidelity [ADR-0012](https://github.com/Proper-Time-Physics-Institute/ferro-fidelity/pull/53) "Generic ODE solvers" and its ADR-0001 amendment of 2026-12-13 (ferro-fidelity PR #53), ferro-fidelity NUM-030…NUM-033; [ADR-0002](0002-real-scalar-and-precision-modes.md) and [ADR-0017](0017-real-scalar-moves-to-ferro-fidelity.md) (`Real` in ferro-fidelity, pinning by SHA), [ADR-0008](0008-integrator-strategy.md), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md), [ADR-0004](0004-test-vector-provenance-format.md), [ADR-0013](0013-benchmark-and-long-run-infrastructure.md), [COVERAGE-MAP.md](../strategy/COVERAGE-MAP.md) gap 2 and §5/§7, NUM-002/010/025, TST-005, NUM-021, CI-010, DEP-008. Requirements: NUM-026…NUM-029 (draft).

## Context and Problem Statement
FerroAstro's integrators are specialised for the Mercury ladder and DE440 reproduction (ADR-0008): IAS15 and IRK16 (`ferroastro-integrators`), fixed-step ABM (`ferroastro-abm`, started by a crate-private, fixed-step copy of the DOP853 8th-order tableau in `src/dp8.rs`) and Wisdom–Holman (`ferroastro-symplectic`). The coverage map (gap 2) records the missing parts:
* a general ODE layer with error-controlled embedded Runge–Kutta pairs;
* variational equations and a state-transition matrix (STM), which covariance, orbit determination and ephemeris fitting all need.

NUM-025, a Taylor/AD stretch goal, is the only requirement that names variational equations.

The first version of this ADR (PR #84 at `dd186f0`) put the whole layer in a new FerroAstro crate. The founder decided otherwise on 2026-12-13. This revision records those decisions and keeps in FerroAstro only what is astrodynamical.

## Owner decisions (founder, 2026-12-13, questionnaire on #84)
* **D-A Placement (was Q1).** The generic ODE solvers belong in **ferro-fidelity, as an L2 crate**. ferro-fidelity ADR-0001's exclusion "Taylor jets and integrators" covers only astrodynamics-specific integrators and Taylor jets, not generic ODE solvers. ferro-fidelity amends ADR-0001 and designs the crate in its ADR-0012 (PR #53).
* **D-B Milestone (was Q6).** NUM-026…NUM-029 go on **M5's key list** (ROADMAP.md, Key-list changes).

## Decision Drivers
* One home per piece of mathematics: generic solvers in ferro-fidelity, astrodynamics in FerroAstro (ferro-fidelity ADR-0001 as amended).
* FerroAstro's reproducibility is for a FerroAstro commit together with its pinned ferro-fidelity commit (ADR-0017 item 4).
* The existing integrators and their evidence (NUM-001…010, NUM-023, CI-010) must not change by a bit.
* Clean room (DEP-008): papers and books only. Every acceptance number comes from a pre-registered vector (ADR-0004); none is invented here.

## Considered Options
* **Split as decided:** generic solvers and the variational augmentation in ferro-fidelity; Jacobians, STM assembly for orbits, orbit oracles and the consumers in FerroAstro (chosen, per D-A).
* All of it in a new FerroAstro crate `ferroastro-ode` (the first version of this ADR; superseded by D-A).
* All of it in ferro-fidelity, Jacobians included (rejected: force models are astrodynamics, ADR-0001).

## Decision Outcome

### What ferro-fidelity provides (ADR-0012 there; FerroAstro only refers to it)
`ferro-fidelity-ode` (L2) provides the following:
* DOPRI5 and DOP853, with the error norm, step-size controller (including the per-method exponents), dense output and switching-function events;
* the variational (forward-sensitivity) augmentation from a caller-supplied Jacobian, integrated in the same steps and stages and excluded from the error norm by default;
* checkpoints and determinism (ferro-fidelity NUM-030…NUM-033).

Error control conventions are owned there; this ADR does not restate them. ferro-fidelity ROADMAP places the work at step 10, after FFT (8) and RNG (9). **FerroAstro M5 depends on that step.** Whether to pull it earlier is with the founder.

### What FerroAstro keeps
1. **Adapter and consumers (NUM-026).** `ferroastro-integrators` gets an adapter that presents a `SecondOrderSystem` (ẍ = f(t, x, ẋ)) and its Jacobian to `ferro-fidelity-ode` as a first-order system. The adapter fixes the state layout (positions then velocities per body), units and time argument. FerroAstro depends on `ferro-fidelity-ode` at the same full-SHA pin as `ferro-fidelity-real` (ADR-0017 item 2); `deny.toml` already allows that git source.
2. **DOP853 tableau move (NUM-026).** ABM's start-up stops using its private `dp8_table.rs` and uses ferro-fidelity's DOP853 table. Condition: every ABM vector passes unchanged and ABM's outputs and checkpoints are **bit-identical** to the commit before the move. Both tables are the same 30-digit decimals stored as double-word pairs, and the fixed-step 8th-order path does the same arithmetic. If bit-identity fails, the move does not land. It is a separate PR after ferro-fidelity step 10.3.
3. **Orbit events (NUM-027).** Perihelion (r·v = 0) and other orbit events go through ferro-fidelity's switching-function API. FerroAstro's own event conventions (NUM-010) apply unchanged.
4. **Force-model Jacobians (NUM-028).** A Jacobian extension of `SecondOrderSystem` (∂a/∂x, ∂a/∂ẋ, ∂a/∂p) lives next to that trait in `ferroastro-integrators`, and `ferroastro-forces` implements it.
   * The first terms are the Newtonian point-mass N-body term, whose pairwise blocks are GM(3 r rᵀ/r⁵ − I/r³) with their reactions, and the solar J₂ term. The first parameters are GM and J₂.
   * ∂a/∂ẋ is non-zero for the velocity-dependent 1PN terms. The EIH, Lense–Thirring, geocentric-Moon tidal and comparison-model Jacobians follow (Q4).
   * A system without a Jacobian is refused when an STM is requested (typed error, `FA-E` code).
5. **Jacobian checker (NUM-028).** Every supplied Jacobian is compared with two references:
   * a forward-mode dual-number evaluation of the same `Real`-generic force code, which is exact to round-off and needs no step choice;
   * central finite differences.

   The dual-number type (`Dual<R, N>` implementing ferro-fidelity's `Real`) is **FerroAstro test support** with no public API. ferro-fidelity's ADR-0012 does not need it (recommendation, was Q2). A force path that calls `to_f64` drops the derivative part, and the checker's disagreement with the differences exposes that.
6. **STM assembly and use for orbits (NUM-028).**
   * FerroAstro assembles the 6N × 6N STM and the parameter sensitivities for N-body states and maps them to its typed states (ADR-0001).
   * At a located orbit event it applies the event-time correction f·∂t_e/∂y₀, with ∂t_e/∂y₀ = −(∂g/∂y · Φ)/(dg/dt), when the event is a measurement surface. ferro-fidelity leaves that correction to the caller.
   * The STM is the derivative of the numerical solution **for the accepted step sequence treated as fixed**. The dependence of adaptive step sizes on y₀ is not differentiated.
7. **Orbit oracles (NUM-026…NUM-028).**
   * Kepler orbits from `ferroastro-analytic`'s universal-variable propagator.
   * The STM from Goodyear's 1965 closed-form two-body partials, and from the dual-number derivative of that propagator, which shares no code with the ODE layer.
   * Hamiltonian structure checks for the Newtonian problems: Φᵀ𝕁Φ = 𝕁, det Φ = 1, and composition.
   * Hipparchus 4.0.3 and Orekit 13.1.9 through the existing oracle image (`ci/oracles/orekit`, which already ships `hipparchus-ode`). This covers `DormandPrince54Integrator` and `DormandPrince853Integrator` on orbit problems, and the STM through Orekit's documented matrices API. They are driven from files through the documented API only (ADR-0009). Hipparchus is Apache-2.0, but neither repository uses its source as an implementation reference, so the oracle stays independent. Agreement is not bitwise; the bands are measured and pre-registered.

   Generic problems (linear systems, Hairer's test problems, order checks) are ferro-fidelity's evidence, not repeated here.
8. **Determinism in FerroAstro (NUM-029).**
   * Requesting the STM through FerroAstro's path leaves the nominal trajectory bit-identical (under ferro-fidelity's default error norm).
   * FerroAstro's checkpoints (CI-010) carry ferro-fidelity's `Checkpoint` and resume bit for bit.
   * Results are reproducible for the FerroAstro commit and the pinned ferro-fidelity commit.

### Recommendations (not owner decisions)
* **Q2:** the dual-number type stays FerroAstro test support (above).
* **Q3:** sensitivities are excluded from the error norm by default (ferro-fidelity ADR-0012), so the nominal trajectory is unchanged. Their accuracy is then uncontrolled; it is measured and reported, and a run that needs it controlled selects the inclusive option.
* **Q5:** event location uses `ferro-fidelity-roots` (inside ferro-fidelity-ode).
* **Q7:** Gragg–Bulirsch–Stoer is the second method family, as an independent cross-check for DOP853 (ferro-fidelity ADR-0012's deferred table).
* STM through IAS15, IRK16 or ABM (Rein & Tamayo 2016 for IAS15), and a mixed double-double nominal with an f64 STM, are deferred until a use needs them.

### Relation to NUM-025
NUM-025 (Taylor integrator with an AD expression graph, stretch) is unchanged in statement, acceptance and status. NUM-028 states the STM capability for orbits independently of the integrator and delivers it first through ferro-fidelity's RK pairs. When NUM-025 is built, its variational clause is checked against NUM-028's vectors. The dual-number checker is first-order forward AD and does not provide NUM-025's Taylor jets.

### Consequences
* Good: one generic ODE implementation for the institute; FerroAstro keeps only the physics and the orbit evidence.
* Good: the nominal trajectory is unchanged by asking for the STM; the STM is consistent with that trajectory.
* Bad: M5 now depends on ferro-fidelity step 10, which is scheduled after steps 8 and 9 there; fixes reach FerroAstro only through SHA bumps.
* Bad: with the default error norm the STM's accuracy is not controlled, only measured.
* Bad: hand-derived 1PN Jacobians are error-prone; the checker reduces but does not remove that cost. The dual-number type implements the whole `Real` surface, even as test support.
* Neutral: no existing requirement's statement, acceptance or status changes, and no existing integrator's arithmetic changes.

### Confirmation
* The tests of NUM-026…NUM-029 cite them, against vectors pre-registered before the code (ADR-0004); `trace.py --check`.
* ABM's vectors and checkpoints bit-identical across the DOP853 table move.
* `cargo deny check` accepts only the pinned ferro-fidelity source; the pin is shared by every ferro-fidelity crate.
* Review: clean-room attestation (DEP-008) on implementation PRs.

## Open questions for the owner
* **Q4.** Should the 1PN EIH, Lense–Thirring and tidal Jacobians be hand-derived, or come from the dual-number path in production?
* **Q8.** Should ferro-fidelity step 10 move ahead of steps 8 (FFT) and 9 (RNG), since M5 depends on it? This was put to the founder by the coordinator.
* **Q9.** NUM-026…NUM-029 are `medium`. Should they become `high` now that M5 depends on them? D-B settled the milestone, not the criticality.

## More Information
Literature (bibliographic details recalled; sections other than HNW I §II.10 are to be confirmed when the vectors are registered):
* Goodyear 1965, AJ 70, 189–192 (two-body partial derivatives); Shepperd 1985, Celest. Mech. 35, 129–144.
* Rein & Tamayo 2016, MNRAS 459, 2275–2285 (variational equations for N-body integrators; paper only, DEP-008).
* Hairer, Nørsett & Wanner, *Solving ODEs I*, 2nd ed., Springer 1993, §I.14 (derivatives with respect to initial values). The methods and their error control are cited in ferro-fidelity ADR-0012.

History: the first version of this ADR (PR #84 at `dd186f0`) placed the layer in a FerroAstro crate. The founder's D-A moved it to ferro-fidelity. The review of that version (w6:p1, 2026-12-13) found the DOP853 controller exponent wrong: it should be err^(−1/8), not −1/6. That correction now lives in ferro-fidelity ADR-0012.
