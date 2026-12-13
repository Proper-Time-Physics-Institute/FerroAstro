---
status: proposed
date: 2026-12-13
decision-makers: maintainer (to decide; proposed by an agent session, open questions listed below)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# General ODE layer and state-transition matrix

Related: [ADR-0002](0002-real-scalar-and-precision-modes.md) and [ADR-0017](0017-real-scalar-moves-to-ferro-fidelity.md) (`Real` scalar, now in ferro-fidelity), [ADR-0008](0008-integrator-strategy.md) (integrator strategy), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md) (oracles), [ADR-0004](0004-test-vector-provenance-format.md) (vectors), [ADR-0013](0013-benchmark-and-long-run-infrastructure.md) (checkpoint/resume), [COVERAGE-MAP.md](../strategy/COVERAGE-MAP.md) gap 2 and §5/§7, ferro-fidelity ADR-0001 (charter and layering), NUM-001/002/010/025, NUM-021, TST-005, CI-010, DEP-008. New requirements: NUM-026…NUM-029 (draft).

## Context and Problem Statement
FerroAstro's integrators are specialised for the Mercury ladder and DE440 reproduction (ADR-0008): IAS15 and Gauss–Legendre IRK16 in `ferroastro-integrators`, fixed-step ABM 8–14 in `ferroastro-abm`, Wisdom–Holman in `ferroastro-symplectic`. All of them integrate a second-order system ẍ = f(t, x, ẋ) (`SecondOrderSystem`). The coverage map (gap 2) records what is missing against the reference stack (Hipparchus/Orekit, ODEPACK, the Hairer–Wanner codes):

* no general first-order ODE layer with embedded, adaptive Runge–Kutta pairs (Dormand–Prince 5(4), DOP853 8(5,3)); the DOP853 8th-order tableau exists only as the crate-private, fixed-step start-up of ABM (`crates/ferroastro-abm/src/dp8.rs`, no error estimate, no dense output);
* no Gragg–Bulirsch–Stoer extrapolation, no variable-step variable-order Adams (Nordsieck), no stiff BDF solver (LSODE/LSODA class);
* no variational equations and no state-transition matrix (STM). The only requirement that names variational equations is NUM-025, a low-criticality stretch goal tied to a Taylor-series integrator with an AD expression graph.

The STM is the prerequisite for covariance propagation, orbit determination and any fit of an ephemeris to observations (coverage map §7). Fitting is a MISSION non-goal *for now* ("Later" row of ROADMAP.md), so this ADR plans the layer and its acceptance; it builds nothing and registers no vector. Which methods come first, where the code lives, what conventions it follows, how the STM and the force-model Jacobians are obtained, and how all of it is checked must be decided before code is written, so that the vectors can be pre-registered (ADR-0004).

## Decision Drivers
* Clean-room provenance (DEP-008, AGENTS.md rule 7): methods are implemented from the published papers and books only.
* Scalar genericity (ADR-0002/0017, NUM-006): the dynamics path is generic over `Real` (f64, double-double, nightly f128), monomorphised.
* Bitwise reproducibility for a build (TST-005, NUM-021, CI-010, ADR-0017 item 4) must carry over to the new layer.
* Every acceptance number comes from a pre-registered vector with provenance; nothing is invented here (ADR-0004, AGENTS.md rule 1).
* Minimal first scope: each method costs a tableau, a controller, dense output, tests and oracle runs. Only what a named downstream use needs comes first.
* The existing integrators and their evidence (NUM-001…010, NUM-023, CI-010 checkpoints) must not change by a bit.
* Layering: FerroAstro forbids same-layer and upward crate edges (`tools/check_layers.py`); ferro-fidelity ADR-0001 keeps "Taylor jets and integrators (FerroAstro solvers package E)" out of ferro-fidelity.

## Considered Options

**D1 Placement**
* D1-a: a new FerroAstro crate `ferroastro-ode` below `ferroastro-integrators` (chosen).
* D1-b: extend `ferroastro-integrators`.
* D1-c: a new ferro-fidelity L2 crate (`ferro-fidelity-ode`).

**D2 First methods**
* D2-a: DOPRI5 and DOP853 only, the rest deferred with named triggers (chosen).
* D2-b: DOP853, Gragg–Bulirsch–Stoer and variable-order Adams at once (the coverage map's suggestion 4).
* D2-c: a full ODEPACK-class set including stiff BDF/LSODA.

**D3 STM approach**
* D3-a: variational equations integrated alongside the nominal solution, in the same steps and stages, with Jacobians supplied by the force model (chosen).
* D3-b: forward-mode automatic differentiation of the whole integration through a dual-number `Real` backend.
* D3-c: finite differences of whole integrations.
* D3-d: wait for the Taylor integrator of NUM-025 and its AD expression graph.

**D4 Force-model Jacobians**
* D4-a: hand-derived closed-form Jacobians per force term, each checked against a dual-number evaluation of the same force code and against central differences (chosen).
* D4-b: dual-number evaluation of the force code as the production Jacobian for every term.
* D4-c: finite-difference Jacobians.

## Decision Outcome

### D1 Placement: new crate `ferroastro-ode` in FerroAstro (D1-a)
* A new crate `ferroastro-ode` holds the general first-order layer: the `FirstOrderSystem<R: Real>` trait (y′ = f(t, y)) and its Jacobian extension, the Butcher tableaux, the error norm and step-size controller, dense output, switching-function event location, the variational augmentation and the checkpoint state.
* It depends only on `ferroastro-real` (the ADR-0017 shim, later `ferro-fidelity-real` directly) and, if it uses FerroAstro's error-code type, on `ferroastro-core`. It is placed at the lowest layer those dependencies allow (L1 or L2), so below `ferroastro-integrators` (L4) and `ferroastro-abm` (L6), which may then depend on it. Placing the name in `tools/check_layers.py` and in ARCHITECTURE.md is done by the implementing PR (both are review-gated).
* The Jacobian extension of `SecondOrderSystem` (∂a/∂x, ∂a/∂ẋ, ∂a/∂p) lives next to that trait in `ferroastro-integrators`, together with the adapter that turns a second-order system and its Jacobian into the augmented first-order system. `ferroastro-forces` implements it.
* The DOP853 tableau moves from `ferroastro-abm` into `ferroastro-ode`, and ABM's start-up uses it from there. Condition for that move: every ABM vector and checkpoint stays bitwise identical (the fixed-step 8th-order path is the same arithmetic on the same `(hi, lo)` coefficients). It is a separate PR.
* The crate has no astrodynamical content, so it could move to ferro-fidelity later by the ADR-0017 pattern (move plan, pinned SHA, shim). That is **open question Q1**; until it is decided the layer is built in FerroAstro, as ferro-fidelity ADR-0001 currently reads.

### D2 First methods: DOPRI5 and DOP853; everything else deferred (D2-a)
In scope first (NUM-026):
* **DOPRI5**, the Dormand–Prince 5(4) pair, 7 stages, FSAL (Dormand & Prince 1980; HNW I).
* **DOP853**, the Dormand–Prince 8th-order formula with the 8(5,3) error estimator and 7th-order dense output (Prince & Dormand 1981; HNW I §II.10).

These two cover what the coverage map's downstream uses need first: a general-purpose non-stiff integrator at low and high accuracy, a high-order reference with dense output, the carrier for the variational equations, and the same two integrators that the Orekit/Hipparchus oracle already runs (`ci/oracles/orekit/settings.toml` uses `DormandPrince853`).

Deferred, each to get its own requirements (new NUM IDs) and vectors when scheduled:
| Method | Trigger for scheduling | Literature |
|---|---|---|
| Gragg–Bulirsch–Stoer extrapolation (GBS) | a use that needs very tight tolerances at low cost per digit, or a cross-check family for DOP853 | Gragg 1965; Bulirsch & Stoer 1966; HNW I §II.9 |
| Variable-step variable-order Adams (Nordsieck form) | a use with expensive forces and smooth long arcs (ephemeris-fit style), beyond fixed-step ABM | Nordsieck 1962; HNW I Ch. III |
| Stiff BDF (LSODE class), automatic stiff/non-stiff switching (LSODA class) | a stiff model (thermal, attitude, chemistry); orbital dynamics is not stiff. Needs an LU solver, which neither repository has (coverage map §9) | Hindmarsh 1983; Radhakrishnan & Hindmarsh 1993; Petzold 1983; HNW II Ch. V |
| PI step-size control | measured benefit on the NUM-026 test problems | Gustafsson 1991; HNW II §IV.2 |
| STM through IAS15, IRK16 or ABM | a use that needs an STM along a production (ladder or ephemeris-mode) trajectory | Rein & Tamayo 2016 (second-order variational equations with IAS15/WHFast) |
| Taylor integrator with AD (NUM-025) | unchanged: stretch goal, "Later" | Biscani & Izzo 2021 |

ODEPACK's description is taken from Hindmarsh's papers and the LLNL report; the ODEPACK source is not needed and is not read.

### D3 Error control and dense output conventions
* **Error norm.** The scaled root-mean-square norm of HNW I §II.4: err = √((1/n) Σᵢ (eᵢ / scᵢ)²), scᵢ = atolᵢ + rtolᵢ · max(|y₀ᵢ|, |y₁ᵢ|), with atol and rtol each a scalar or a per-component vector. A step is accepted when err ≤ 1. Hipparchus uses the same form of scaled norm, which keeps the oracle comparison meaningful.
* **Controller.** The standard controller of HNW I §II.4: h_new = h · min(facmax, max(facmin, fac · err^(−1/(q+1)))), with q the order of the lower member of the pair (DOP853 uses its combined 5/3 estimator as HNW I §II.10 describes). After a rejection the step may not grow. The default factors are transcribed from the source with provenance when the vectors are registered; none is stated here. Limits (minimum |h|, consecutive rejections, maximum steps) fail with stable `FA-E` codes, never panic.
* **The controller runs in f64 for every backend**, from the f64 value of the error norm, as IAS15 already does. A double-double run therefore chooses its steps by the same rule; only the solution carries the extra precision.
* **Initial step.** The automatic starting-step algorithm of HNW I §II.4, or a user-given h₀.
* **Direction and end point.** Forward and backward integration; the last step is shortened to land on t_end exactly. **Output times are served by dense output, never by shortening steps**, so the output cadence cannot change the trajectory (NUM-029).
* **Dense output.** Opt-in, as for IAS15 (NUM-010). DOPRI5: its 4th-order continuous extension; DOP853: its 7th-order continuous extension with the three extra stages (HNW I §II.6 and §II.10). Extra stages are evaluated only when dense output is requested and never feed back into the step.
* **Events.** A general switching function g(t, y) with a direction filter (rising, falling, both) and a terminal flag, located on the dense interpolant to a time tolerance. NUM-010's r·v = 0 perihelion is one instance. The root finder is the bracketing solver of `ferro-fidelity-roots`, taken at the same pinned ferro-fidelity commit as `ferro-fidelity-real` (ADR-0017 item 2), because it reports bracket and residual and never hits a silent cap; if the maintainer prefers no second ferro-fidelity crate, the Illinois regula falsi of `Ias15::locate_event` is the fallback (**open question Q5**). A terminal event stops the integration at the located time with the interpolated state.
* **Coefficients.** DOPRI5 coefficients are rationals and are built in each backend from integer numerator and denominator. DOP853 coefficients are irrational and are stored as binary64 `(hi, lo)` pairs from 30-digit decimals, as `dp8_table.rs` already is. The route that `tools/abm_dp8.py` established applies to the error-estimator and dense-output coefficients too: transcribed from a permissively licensed table (SciPy, BSD-3) of Hairer's published coefficients and verified independently in ≥ 50-digit arithmetic, by the Butcher order conditions for the main and embedded weights and by the order conditions of the continuous extension.

### D4 STM approach: variational equations alongside the nominal solution (D3-a)
* On request the layer integrates Φ′ = J(t, y) Φ, Φ(t₀) = I, with J = ∂f/∂y, and for a declared parameter vector p the sensitivity S′ = J S + ∂f/∂p, S(t₀) = 0 (or given). For second-order systems the adapter forms the variational equations from ∂a/∂x and ∂a/∂ẋ (the latter is non-zero for the velocity-dependent 1PN terms).
* The augmented system is integrated **in the same steps and stages** as the nominal solution. Applied this way a Runge–Kutta method gives the exact derivative of its own numerical map with respect to the initial values ("internal differentiation", HNW I §I.14 and Bock 1981; section to be confirmed). The STM is then consistent with the trajectory it belongs to, which is what a least-squares fit needs.
* **The variational components are excluded from the error norm by default**, so requesting the STM does not change the nominal trajectory by a bit (NUM-029). An option includes them, which controls the STM's own accuracy at the cost of a different step sequence. Which default to keep is **open question Q3**; this ADR recommends exclusion.
* The STM is covered by dense output and by checkpoint/resume.
* **Precision.** The STM is carried in the same `Real` as the nominal state. A mixed mode (double-double nominal state, f64 variational state, in the spirit of the Subbotin scheme of NUM-007) is deferred until its accuracy is measured.

Why not the alternatives:
* **D3-b, dual-number AD of the whole integration.** It would need a `Dual<R, N>` type implementing the entire `Real` trait (transcendentals, `to_f64`, `total_cmp`, `floor`, `rem_euclid`, `from_parts`), and every integrator array becomes N + 1 wide. Because the controller runs on f64 values, it would reproduce the same step sequence, which makes it an excellent **test oracle** for D3-a (NUM-028 acceptance (f)), but a costly production path, and it does not combine with the mixed-precision scheme. It is kept as the oracle.
* **D3-c, finite differences.** Truncation against cancellation, a step choice per component, 2n extra integrations for central differences, and an adaptive step sequence that changes discontinuously with the perturbation unless frozen. Kept only as a smoke check.
* **D3-d, Taylor/AD (NUM-025).** Stays a stretch goal. It is not a prerequisite: NUM-028 states the STM capability without fixing the integrator, so a future Taylor integrator meets the same acceptance.

### D5 Force-model Jacobians: closed forms, checked by dual numbers and differences (D4-a)
* The Jacobian is supplied by the system through a trait method (first order: ∂f/∂y and ∂f/∂p; second order: ∂a/∂x, ∂a/∂ẋ, ∂a/∂p). A system without one cannot request an STM (a typed refusal, not a silent fallback).
* **First set:** Newtonian point-mass N-body (pairwise blocks GM(3 r rᵀ / r⁵ − I / r³) and their reactions, derived here from the closed-form acceleration) and the solar J₂ term, with GM and J₂ as the first parameters. The 1PN EIH, Lense–Thirring, geocentric-Moon tidal and comparison-model terms follow; whether they are hand-derived or use the dual-number path is **open question Q4**.
* **Jacobian checker.** Every supplied Jacobian is compared with (i) a forward-mode dual-number evaluation of the same force code, which is exact to round-off and independent of a step choice, and (ii) central finite differences. This needs a `Dual<R, N>` type that implements `Real`. Because the force code is generic over `Real`, it runs unchanged on it. A force path that calls `to_f64` drops the derivative part; the checker's disagreement with the differences exposes that, which is part of its purpose. Where the type lives (FerroAstro test support, or a ferro-fidelity L0 crate under its own ADR) is **open question Q2**; this ADR recommends FerroAstro test support first, with no public API.

### D6 Determinism (NUM-029)
The existing determinism requirements are general: TST-005 (same platform, same output), NUM-021 (force kernels, fixed reduction order, explicit FMA), CI-010 (bitwise resume), NUM-022 (batches). NUM-029 refines them for this layer and adds invariances that only an adaptive solver has: dense output, output times, non-terminal events and the STM (with the default error norm) never change the nominal step sequence; the controller state is part of the checkpoint; no implicit FMA. Reproducibility is for a FerroAstro commit together with its pinned ferro-fidelity commit (ADR-0017 item 4).

### D7 Oracles
* **Analytic closed forms:** the harmonic oscillator (solution, STM and ∂/∂ω); linear systems y′ = A y with pre-registered A whose exp(A t) has a closed form (the STM is exp(A (t − t₀)) exactly); the Kepler problem (solution from `ferroastro-analytic`'s universal-variable propagator; STM from Goodyear's 1965 closed form, and from the dual-number derivative of that propagator, which shares no code with the ODE layer).
* **Structural properties:** for Hamiltonian problems Φᵀ 𝕁 Φ = 𝕁 and det Φ = 1; composition Φ(t₂, t₀) = Φ(t₂, t₁) Φ(t₁, t₀); time reversal.
* **Hairer's non-stiff test problems** of HNW I §II.10 (the Arenstorf orbit AREN, the Pleiades PLEI, the rigid-body Euler equations EULR, the Brusselator BRUS, and Lorenz LRNZ over a short span), with reference solutions computed in high precision by `mpmath` (BSD-3, already used under `tools/`) or taken from the book with provenance; the list is checked against the book when the vectors are registered.
* **Hipparchus 4.0.3 through the existing Orekit oracle image** (`ci/oracles/orekit`, which already ships `hipparchus-ode`): `DormandPrince54Integrator` and `DormandPrince853Integrator` on the same problems and tolerances, and the STM of a Kepler and a small N-body problem through Orekit's documented matrices API. Driven through the documented API only (ADR-0009), from files. Hipparchus is Apache-2.0, so DEP-008 does not forbid reading it, but FerroAstro's implementation is written from the literature and does not use the Hipparchus source, so the oracle stays independent of the code it checks. Agreement is not bitwise (initial-step and controller details differ); the bands are measured and pre-registered. Whether Hipparchus's field integrators with its high-precision `Dfp` type can serve as a high-precision oracle is to be measured.
* **Order checks:** fixed-step mode, observed order 5 and 8 (as `ABM-DP8-ORDER-SLOPE` does for the start-up), and the observed order of the continuous extensions.

### D8 Precision backends
f64 and double-double are supported from the start and tested; f128 compiles on the pinned nightly in the existing `f128` job. Coefficients as in D3. The controller and the event tolerance are in f64 for every backend. Expected double-double accuracy is to be measured, not assumed.

### Relation to NUM-025 and the new requirements
* **NUM-025** (stretch, low) asks for a Taylor-series integrator with an AD expression graph *supporting* variational equations. It is not changed in statement, acceptance or status. NUM-028 states the variational/STM capability itself, integrator-agnostic and first delivered on the NUM-026 pairs. When NUM-025 is built, its variational clause is checked against NUM-028's vectors. The forward-mode dual type of D5 is first-order only; NUM-025's Taylor jets are a separate, higher-order AD and are not implied by it. NUM-025's `related` and `notes` point to NUM-028.
* **NUM-026** embedded RK pairs and the controller. **NUM-027** dense output and switching-function events for the layer; it refines NUM-010, which already applies to "each integrator". **NUM-028** variational equations, STM, parameter sensitivities, Jacobians and the checker. **NUM-029** determinism and invariances; it refines TST-005, NUM-021 and CI-010 for the layer.
* All four are `draft` and `medium`: the layer is on no ladder rung and on no milestone key list. If an M5 exit or a PHY rung comes to depend on it, the maintainer re-rates them (**Q6**).

### Consequences
* Good: a general integrator family with error control and dense output, from the same literature as the reference stack, checked against an oracle FerroAstro already runs.
* Good: the STM comes with consistent derivatives of the numerical map, and the nominal trajectory is unchanged by requesting it.
* Good: the minimal first set keeps the work bounded; every deferred method has a trigger and a literature source.
* Good: the crate has no astrodynamical content and no upward edges, so a later move to ferro-fidelity stays possible.
* Bad: a new crate and a new trait to maintain; the second-order adapter adds a path parallel to the existing integrators.
* Bad: hand-derived Jacobians are error-prone for the 1PN terms; the checker mitigates but does not remove that cost.
* Bad: the dual-number type is a sizable piece of code (the whole `Real` surface), even as test support.
* Neutral: nothing here changes an existing requirement's statement, acceptance or status, or an existing integrator's arithmetic.

### Confirmation
* The NUM-026…NUM-029 tests, once written against vectors pre-registered before the code (ADR-0004), cite their IDs; `trace.py --check` covers them.
* `tools/check_layers.py` with `ferroastro-ode` placed below `ferroastro-integrators`.
* ABM's existing vectors and checkpoints bitwise unchanged after the DOP853 tableau moves (D1).
* The coefficient checker (extension of `tools/abm_dp8.py`) runs in the `python` job.
* Review: implementation PRs carry the clean-room attestation (DEP-008) and cite only the literature below.

## Pros and Cons of the Options

### D1-a New FerroAstro crate (chosen)
* Good: independent of the ladder integrators; low layer, so ABM and the integrators can reuse it.
* Good: consistent with ferro-fidelity ADR-0001 as written.
* Bad: one more crate.

### D1-b Extend `ferroastro-integrators`
* Good: no new crate; the error type and `SecondOrderSystem` are already there.
* Bad: mixes general first-order solvers into a crate specialised for the ladder; ABM's start-up could still not share it without the crate growing further; a later move to ferro-fidelity would mean splitting the crate.

### D1-c New ferro-fidelity L2 crate
* Good: an ODE solver is generic mathematics like quadrature and root finding; the closed downstream consumer could use it.
* Bad: ferro-fidelity ADR-0001 lists "Taylor jets and integrators (FerroAstro solvers package E)" as out of scope, and its growth rule needs a consumer issue and an ADR there. Whether the exclusion covers generic ODE solvers or only the Taylor work of package E is a reading the owner must make (Q1). The pin-and-bump cycle of ADR-0017 would slow iteration while the layer is new.

### D2-b DOP853, GBS and variable-order Adams together
* Good: matches the coverage map's suggested order 4 in one step.
* Bad: triples the work and oracle runs before any user exists for GBS or Nordsieck Adams.

### D2-c Full ODEPACK-class set
* Bad: stiff solvers need LU and sparse linear algebra that neither repository has; orbital dynamics is not stiff.

### D3-a Variational equations alongside (chosen)
* Good: exact derivative of the numerical map; works for any explicit RK and later for other integrators; nominal trajectory unchanged.
* Bad: needs a Jacobian per force term.

### D3-b Dual-number AD through the whole integrator
* Good: no Jacobian code; same step sequence.
* Bad: the whole `Real` surface for a dual type; N + 1 wide integrator state; no mixed precision. Kept as the oracle.

### D3-c Finite differences
* Good: trivial to write.
* Bad: accuracy limited by step choice; discontinuous under adaptive control. Smoke check only.

### D3-d Taylor/AD (NUM-025)
* Good: high order, derivatives come with the jets.
* Bad: stretch goal with no schedule; would make the STM wait for it.

### D4-a Closed-form Jacobians with a checker (chosen)
* Good: fastest at run time; each term reviewable against its derivation.
* Bad: error-prone for 1PN; the checker is mandatory.

### D4-b Dual-number Jacobians in production
* Good: no derivations.
* Bad: cost grows with the number of directions; any `to_f64` in a force path silently drops derivatives.

### D4-c Finite-difference Jacobians
* Bad: limited accuracy and a step choice per component.

## Open questions for the owner
* **Q1 Placement.** Does ferro-fidelity ADR-0001's exclusion "Taylor jets and integrators (FerroAstro solvers package E)" cover generic ODE solvers? If not, should `ferroastro-ode` move to a ferro-fidelity L2 crate later (by the ADR-0017 pattern) or start there? This ADR builds in FerroAstro until decided.
* **Q2 Dual-number type.** FerroAstro test support (recommended first) or a ferro-fidelity L0 crate implementing `Real`?
* **Q3 STM error control.** Keep the variational components out of the error norm by default (recommended; the nominal trajectory is unchanged), or include them?
* **Q4 1PN and other Jacobians.** Hand-derive the EIH, Lense–Thirring and tidal Jacobians, or use the dual-number path for them in production?
* **Q5 Event root finder.** Take `ferro-fidelity-roots` at the pinned commit (recommended), or keep the Illinois solver of `Ias15::locate_event`?
* **Q6 Milestone and criticality.** Which milestone key list, if any, takes NUM-026…NUM-029 (today none; the "Later" row's observational fitting is the first use), and should they stay `medium`?
* **Q7 Second method family.** After DOPRI5/DOP853, which deferred method comes first: GBS (recommended as an independent cross-check family) or variable-order Adams?

## More Information
Literature (implementation sources; bibliographic details are from memory and are checked when the vectors are registered, so section numbers other than HNW I §II.10, which the repository already cites, are to be confirmed):
* Hairer, Nørsett & Wanner, *Solving Ordinary Differential Equations I: Nonstiff Problems*, 2nd ed., Springer 1993 (HNW I): §I.14 (derivatives with respect to initial values and parameters), §II.4 (error estimation and step-size selection), §II.6 (dense output), §II.9 (extrapolation), §II.10 (DOP853, numerical comparisons and test problems), Ch. III (multistep methods).
* Hairer & Wanner, *Solving Ordinary Differential Equations II: Stiff and Differential-Algebraic Problems*, 2nd ed., Springer 1996 (HNW II): §IV.2 (step-size control), Ch. V (multistep methods for stiff problems).
* Dormand & Prince 1980, "A family of embedded Runge–Kutta formulae", J. Comput. Appl. Math. 6, 19–26.
* Prince & Dormand 1981, "High order embedded Runge–Kutta formulae", J. Comput. Appl. Math. 7, 67–75.
* Gragg 1965, SIAM J. Numer. Anal. 2, 384–403; Bulirsch & Stoer 1966, Numer. Math. 8, 1–13.
* Nordsieck 1962, Math. Comp. 16, 22–49.
* Hindmarsh 1983, "ODEPACK, a systematized collection of ODE solvers", in *Scientific Computing* (IMACS), North-Holland, 55–64; Radhakrishnan & Hindmarsh 1993, *Description and Use of LSODE*, LLNL report UCRL-ID-113855; Petzold 1983, SIAM J. Sci. Stat. Comput. 4, 136–148.
* Gustafsson 1991, ACM Trans. Math. Softw. 17, 533–554 (PI step-size control).
* Bock 1981, internal numerical differentiation (Springer Series in Chemical Physics 18).
* Goodyear 1965, AJ 70, 189–192 (closed-form two-body partial derivatives); Shepperd 1985, Celest. Mech. 35, 129–144.
* Rein & Tamayo 2016, MNRAS 459, 2275–2285 (variational equations for N-body integrators; the paper only, DEP-008).

Planning inputs: [COVERAGE-MAP.md](../strategy/COVERAGE-MAP.md) (gap 2, §5, §7, suggested order item 4); ferro-fidelity `docs/adr/0001-charter-scope-and-layering.md`.
