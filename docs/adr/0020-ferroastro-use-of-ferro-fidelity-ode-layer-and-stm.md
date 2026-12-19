---
status: proposed
date: 2026-12-13
decision-makers: founder (D-A to D-F, 2026-12-13, questionnaires on #84 and #86); maintainer (the rest, open)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# FerroAstro use of the ferro-fidelity ODE layer and the state-transition matrix

Related: ferro-fidelity [ADR-0012](https://github.com/Proper-Time-Physics-Institute/ferro-fidelity/blob/main/docs/adr/0012-generic-ode-solvers.md) "Generic ODE solvers" and its ADR-0001 amendment of 2026-12-13 (ferro-fidelity PR #53), ferro-fidelity NUM-030…NUM-033; [ADR-0002](0002-real-scalar-and-precision-modes.md) and [ADR-0017](0017-real-scalar-moves-to-ferro-fidelity.md) (`Real` in ferro-fidelity, pinning by SHA), [ADR-0008](0008-integrator-strategy.md), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md), [ADR-0004](0004-test-vector-provenance-format.md), [ADR-0013](0013-benchmark-and-long-run-infrastructure.md), [COVERAGE-MAP.md](../strategy/COVERAGE-MAP.md) gap 2 and §5/§7, NUM-002/010/025, TST-005, NUM-021, CI-010, DEP-008. Requirements: NUM-026…NUM-029 (draft).

## Context and Problem Statement
FerroAstro's integrators are specialised for the Mercury ladder and DE440 reproduction (ADR-0008): IAS15 and IRK16 (`ferroastro-integrators`), fixed-step ABM (`ferroastro-abm`, started by a crate-private, fixed-step copy of the DOP853 8th-order tableau in `src/dp8.rs`) and Wisdom–Holman (`ferroastro-symplectic`). The coverage map (gap 2) records the missing parts:
* a general ODE layer with error-controlled embedded Runge–Kutta pairs;
* variational equations and a state-transition matrix (STM), which covariance, orbit determination and ephemeris fitting all need.

NUM-025, a Taylor/AD stretch goal, is the only requirement that names variational equations.

The first version of this ADR (PR #84 at `dd186f0`) put the whole layer in a new FerroAstro crate. The founder decided otherwise on 2026-12-13. This revision records those decisions and keeps in FerroAstro only what is astrodynamical.

## Owner decisions (founder, 2026-12-13, questionnaire on #84)
* **D-A Placement (was Q1).** The generic ODE solvers belong in **ferro-fidelity, as an L2 crate**. ferro-fidelity ADR-0001's exclusion "Taylor jets and integrators" covers only astrodynamics-specific integrators and Taylor jets, not generic ODE solvers. ferro-fidelity amends ADR-0001 and designs the crate in its ADR-0012 (PR #53).
* **D-B Milestone (was Q6).** NUM-026…NUM-029 go on **M5's key list** (ROADMAP.md, Key-list changes).

Founder, 2026-12-13, third questionnaire:
* **D-C Jacobians of the relativistic and tidal terms (was Q4).** The Jacobians of the 1PN EIH, Lense–Thirring and tidal terms come from a **forward-mode dual-number evaluation of the `Real`-generic force code, in production**. The point-mass and J₂ terms keep hand-written closed forms.
* **D-D Criticality (was Q9).** NUM-026…NUM-029 are raised to **high**.
* **D-E Order in ferro-fidelity (was Q8).** ferro-fidelity's ODE step 10 moves ahead of its steps 8 (FFT) and 9 (RNG). That is ferro-fidelity's ROADMAP change, made there in a separate PR.
* **D-F Placement of the dual-number type (was Q10).** The production dual-number type lives in **ferro-fidelity at L0**: a generic `Real` backend `Dual<R, N>` in the crate `ferro-fidelity-dual` (ferro-fidelity ADR-0013, ferro-fidelity PR #57). ferro-fidelity takes it as ROADMAP step 11, right after step 10 and before steps 8 and 9 (founder decision, same day). FerroAstro consumes it through the pinned ferro-fidelity commit; there is no `ferroastro-dual` crate. M5's D-C Jacobians therefore also depend on ferro-fidelity step 11.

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

Error control conventions are owned there; this ADR does not restate them. ferro-fidelity ROADMAP places the work at step 10, which by D-E comes before its steps 8 (FFT) and 9 (RNG). **FerroAstro M5 depends on that step.**

### What FerroAstro keeps
1. **Adapter and consumers (NUM-026).** `ferroastro-integrators` gets an adapter that presents a `SecondOrderSystem` (ẍ = f(t, x, ẋ)) and its Jacobian to `ferro-fidelity-ode` as a first-order system. The adapter fixes the state layout (positions then velocities per body), units and time argument. FerroAstro depends on `ferro-fidelity-ode` at the same full-SHA pin as `ferro-fidelity-real` (ADR-0017 item 2); `deny.toml` already allows that git source.
2. **DOP853 tableau move (NUM-026).** ABM's start-up stops using its private `dp8_table.rs` and uses ferro-fidelity's DOP853 table. Conditions, all checked by tests:
   * **Reference digest, registered before the move.** Before the move PR, a PR on `main` registers the vector `ABM-DP8-MOVE-DIGEST`. It holds a SHA-256 digest of ABM's outputs and checkpoints for orders 8–14, f64 and double-double, PECE and PECEC, on pre-registered scenarios. The move PR must reproduce that digest exactly, and every vector citing NUM-002 must pass unchanged.
   * **The tables agree pair by pair.** The two tables have different provenance: FerroAstro's comes from `tools/abm_dp8.py` (HNW I and Hairer's `dop853.f` coefficient table, via SciPy), ferro-fidelity's from SciPy's table checked by its own generator. Whether their `(hi, lo)` pairs, and the arithmetic of the fixed-step 8th-order path, are identical is a **condition to verify, not a fact assumed here**. A test compares the pairs bit for bit (vector `ABM-DP8-TABLE-MISMATCHES`, value 0).

   * **Precision split.** ferro-fidelity ADR-0012 refines the DOP853 coefficients for double-double beyond the 30-digit decimals, which hold only to about 10⁻³⁰. FerroAstro's pairs come from those decimals. The two tables are therefore expected to share the high words, but their low words may differ.
     * `ABM-DP8-TABLE-MISMATCHES` and `ABM-DP8-MOVE-DIGEST` are split into f64 rows (high words; the move requires zero mismatches and the same digest) and double-double rows.
     * If the double-double rows differ, the move still lands, but only as a `golden-change` with maintainer approval. The double-double ABM evidence (NUM-002, NUM-007) is then re-established against the refined table.

   If an f64 check fails, the move does not land. It is a separate PR after ferro-fidelity step 10.3.
3. **Orbit events (NUM-027).** Perihelion (r·v = 0) and other orbit events go through ferro-fidelity's switching-function API. FerroAstro's own event conventions (NUM-010) apply unchanged.
4. **Force-model Jacobians (NUM-028).** A Jacobian extension of `SecondOrderSystem` (∂a/∂x, ∂a/∂ẋ, ∂a/∂p) lives next to that trait in `ferroastro-integrators`, and `ferroastro-forces` implements it.
   * The first terms are the Newtonian point-mass N-body term, whose pairwise blocks are GM(3 r rᵀ/r⁵ − I/r³) with their reactions, and the solar J₂ term. The first parameters are GM and J₂.
   * ∂a/∂ẋ is non-zero for the velocity-dependent 1PN terms. By D-C, the 1PN EIH, Lense–Thirring and tidal (geocentric-Moon) Jacobians are produced by evaluating their force code on the dual-number type of item 5. The comparison-model terms (ADR-0016) are not covered by D-C; they use the same dual path unless the maintainer decides otherwise (recommendation).
   * The dual-number Jacobians are checked like the hand-written ones, against central differences (item 5). The cost of a dual evaluation grows with the number of derivative directions. It is **to be measured** on the M5 models before any performance claim, and the directions may be limited to the bodies and parameters whose sensitivities are requested.
   * A system without a Jacobian is refused when an STM is requested (typed error, `FA-E` code).
5. **Dual-number type and Jacobian checker (NUM-028).**
   * Each hand-written Jacobian (point mass, J₂) is compared with two references: a forward-mode dual-number evaluation of the same `Real`-generic force code, which is exact to round-off and needs no step choice, and central finite differences.
   * Each dual-number Jacobian (1PN EIH, Lense–Thirring, tidal; D-C) is compared with central differences. **Step choice:** per coordinate, h_k = ε^(1/3)·max(1, |x_k|), with ε the base backend's `EPSILON` (2⁻⁵² for f64, 2⁻¹⁰⁴ for double-double), the same step ferro-fidelity ADR-0013 states for its own smoke check (there the step and its agreement band are still to be registered, in ferro-fidelity sub-step 11.2). The step and the acceptance bound of each comparison are pre-registered with the vectors before any Jacobian code.
   * The dual-number type `Dual<R, N>` implements ferro-fidelity's `Real`. **Since D-C it is production code**, no longer test support. Its value part must be bit-identical to `R`'s arithmetic, so evaluating a force on it leaves the nominal acceleration unchanged; that is tested. Its derivative rules for each elementary function need stated accuracy.
   * A force path that calls `to_f64`, or otherwise leaves `Real`, drops the derivative part silently. Under D-C that is a production defect, not just a test artefact. The checker runs in CI on every force term that uses the dual path.
   * **Where the type lives (D-F):** ferro-fidelity L0, crate `ferro-fidelity-dual` (ferro-fidelity ADR-0013), under ferro-fidelity's error-bound and oracle discipline for the derivative rules (its NUM-034 value bit-identity and NUM-035 normalised derivative bounds). FerroAstro adds no dual-number crate of its own.
6. **STM assembly and use for orbits (NUM-028).**
   * FerroAstro assembles the 6N × 6N STM and the parameter sensitivities for N-body states and maps them to its typed states (ADR-0001).
   * **Event-time correction.** ferro-fidelity leaves it to the caller, so FerroAstro applies it at a located orbit event that defines a surface (the event time depends on the initial state).
     * Let y = (x, v) be the first-order state, f(t, y) = (v, a(t, x, v)) its derivative, and g(t, y) the switching function.
     * The total derivative is dg/dt = ∂g/∂t + ∂g/∂y · f(t_e, y(t_e)).
     * Then ∂t_e/∂y₀ = −(∂g/∂y · Φ(t_e, t₀)) / (dg/dt), and the event state's derivative is dy(t_e)/dy₀ = Φ(t_e, t₀) + f(t_e, y(t_e)) ∂t_e/∂y₀. Parameters follow the same pattern with S in place of Φ.
     * A grazing crossing (dg/dt = 0 to within its registered floor) is refused with a typed error rather than divided by.
     * Both event kinds are covered. For a **non-terminal** event, the corrected matrix is reported with the event only; the integration continues with the uncorrected Φ. For a **terminal** event, the run ends at t_e and returns the corrected matrix when it is requested.
     * The STM at a fixed output time needs no correction.
   * The STM is the derivative of the numerical solution **for the accepted step sequence treated as fixed**. The dependence of adaptive step sizes on y₀ is not differentiated.
7. **Orbit oracles (NUM-026…NUM-028).**
   * Kepler orbits from `ferroastro-analytic`'s universal-variable propagator.
   * The STM from Goodyear's 1965 closed-form two-body partials, and from the dual-number derivative of that propagator, which shares no code with the ODE layer.
   * **Structure checks, Newtonian dynamics only.**
     * In the (x, v) layout of item 1, the conserved 2-form is Σᵢ mᵢ dxᵢ ∧ dvᵢ, not the standard one. The check is Φᵀ 𝕁_m Φ = 𝕁_m with 𝕁_m = [[0, M], [−M, 0]] and M = diag(mᵢ I₃), the masses taken proportional to GMᵢ.
     * The standard 𝕁 holds only for equal masses: a correct STM with masses 1:3 fails it by order one (measured in the review of #84; with 𝕁_m the defect is at round-off).
     * The check runs on pre-registered problems in which every body has non-zero GM. With test particles the coupling is one-way and the weighted form is not conserved.
     * det Φ = 1 holds whenever a does not depend on v (trace of ∂f/∂y = tr ∂a/∂v = 0). That covers the point-mass and J₂ terms.
     * Composition Φ(t₂, t₀) = Φ(t₂, t₁) Φ(t₁, t₀) holds for any dynamics.
     * **At 1PN** the velocity-dependent accelerations break both the weighted-form check and det Φ = 1, so neither is applied. 1PN STMs are checked by composition, by the Jacobian checker (item 5) and by central differences of whole integrations with the step sequence frozen.
   * Hipparchus 4.0.3 and Orekit 13.1.9 through the existing oracle image (`ci/oracles/orekit`, which already ships `hipparchus-ode`). This covers `DormandPrince54Integrator` and `DormandPrince853Integrator` on orbit problems, and the STM through Orekit's documented matrices API. They are driven from files through the documented API only (ADR-0009). Hipparchus is Apache-2.0, but neither repository uses its source as an implementation reference, so the oracle stays independent. Agreement is not bitwise; the bands are measured and pre-registered.

   Generic problems (linear systems, Hairer's test problems, order checks) are ferro-fidelity's evidence, not repeated here.
8. **Determinism in FerroAstro (NUM-029).**
   * Requesting the STM through FerroAstro's path leaves the nominal trajectory bit-identical (under ferro-fidelity's default error norm).
   * FerroAstro's checkpoints (CI-010) carry ferro-fidelity's `Checkpoint` and resume bit for bit.
   * Results are reproducible for the FerroAstro commit and the pinned ferro-fidelity commit.

### Recommendations (not owner decisions)
* **Q3:** sensitivities are excluded from the error norm by default (ferro-fidelity ADR-0012), so the nominal trajectory is unchanged. Their accuracy is then uncontrolled; it is measured and reported, and a run that needs it controlled selects the inclusive option.
* **Q5:** event location uses `ferro-fidelity-roots` (inside ferro-fidelity-ode).
* **Q7:** Gragg–Bulirsch–Stoer is the second method family, as an independent cross-check for DOP853 (ferro-fidelity ADR-0012's deferred table).
* STM through IAS15, IRK16 or ABM (Rein & Tamayo 2016 for IAS15), and a mixed double-double nominal with an f64 STM, are deferred until a use needs them.

### Relation to NUM-025
NUM-025 (Taylor integrator with an AD expression graph, stretch) is unchanged in statement, acceptance and status. NUM-028 states the STM capability for orbits independently of the integrator and delivers it first through ferro-fidelity's RK pairs. When NUM-025 is built, its variational clause is checked against NUM-028's vectors. The dual-number checker is first-order forward AD and does not provide NUM-025's Taylor jets.

### Consequences
* Good: one generic ODE implementation for the institute; FerroAstro keeps only the physics and the orbit evidence.
* Good: the nominal trajectory is unchanged by asking for the STM; the STM is consistent with that trajectory.
* Bad: M5 now depends on ferro-fidelity steps 10 and 11 (moved ahead of its steps 8 and 9 by D-E and D-F); fixes reach FerroAstro only through SHA bumps.
* Bad: with the default error norm the STM's accuracy is not controlled, only measured.
* Bad: the dual-number type is production code that implements the whole `Real` surface, with derivative rules that need stated accuracy. Its cost per Jacobian grows with the derivative directions and is not yet measured. A force path that leaves `Real` silently loses derivatives; the CI checker guards against this.
* Neutral: no existing requirement's statement, acceptance or status changes, and no existing integrator's arithmetic changes.

### Confirmation
* The tests of NUM-026…NUM-029 cite them, against vectors pre-registered before the code (ADR-0004); `trace.py --check`.
* ABM's vectors and checkpoints bit-identical across the DOP853 table move.
* `cargo deny check` accepts only the pinned ferro-fidelity source; the pin is shared by every ferro-fidelity crate.
* Review: clean-room attestation (DEP-008) on implementation PRs.

## Open questions for the owner
Q4, Q8, Q9 and Q10 were answered by D-C, D-E, D-D and D-F (2026-12-13). No owner question remains open in this ADR.

## More Information
Literature (bibliographic details are recalled, not checked, and are confirmed when the vectors are registered):
* Goodyear 1965, AJ 70, 189–192 (two-body partial derivatives); Shepperd 1985, Celest. Mech. 35, 129–144 (universal-variable STM). Both are unverified recalls, as in NUM-028.
* Rein & Tamayo 2016, MNRAS 459, 2275–2285 (variational equations for N-body integrators; paper only, DEP-008).
* Hairer, Nørsett & Wanner, *Solving ODEs I*, 2nd ed., Springer 1993, §I.14 (derivatives with respect to initial values; section to be confirmed). The methods and their error control are cited in ferro-fidelity ADR-0012.

History: the first version of this ADR (PR #84 at `dd186f0`) placed the layer in a FerroAstro crate. The founder's D-A moved it to ferro-fidelity. The review of that version (w6:p1, 2026-12-13) found the DOP853 controller exponent wrong: it should be err^(−1/8), not −1/6. That correction now lives in ferro-fidelity ADR-0012.
