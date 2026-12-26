---
status: proposed
date: 2026-12-21
decision-makers: founder (D-1 to D-7, 2026-12-21, questionnaire answers to the maintainer session, recorded on PR #100 by the maintainer)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# A relativistic near-Earth-asteroid benchmark on MPC and Rubin data

Related: [ADR-0004](0004-test-vector-provenance-format.md) (vector provenance), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md) (oracles, data pins), [ADR-0015](0015-evidence-gated-merges.md) (evidence-gated merges), [ADR-0017](0017-real-scalar-moves-to-ferro-fidelity.md) (ferro-fidelity pins), [ADR-0018](0018-earth-orientation-in-ferroastro-erfa.md) (M7 Earth orientation), [ADR-0020](0020-ferroastro-use-of-ferro-fidelity-ode-layer-and-stm.md) (ferro-fidelity ODE layer, STM), [ADR-0021](0021-orekit-port.md) (Orekit port lane); ferro-fidelity ADR-0011 (least squares), ADR-0012 (ODE), ADR-0013 (dual numbers); [MISSION.md](../strategy/MISSION.md), [ROADMAP.md](../strategy/ROADMAP.md); ORG-011, REF-001, LIC-003, DEP-017; requirement family [NEA](../requirements/NEA.md). Long-form plan: [NEA-BENCHMARK-PLAN.md](../strategy/NEA-BENCHMARK-PLAN.md).

## Context and Problem Statement
The flagship is the Mercury perihelion precession ladder (MISSION.md). Near-Earth asteroids (NEAs) with small perihelia and large eccentricities show the same relativistic perihelion advance: for (1566) Icarus, Δω = 6πGM/[c²a(1 − e²)] per orbit gives about 10″ per century. The Minor Planet Center (MPC) publishes their optical astrometry, and since 2025 it includes observations of the Vera C. Rubin Observatory (code X05). Rubin's catalogues are reserved to data-rights holders, but every Rubin observation reported to the MPC is public (plan §1 and §4; MPC FAQ, plan source [10]).

The maintainer's scoping note of 2026-12-20 (an institute research note, not in this repository; sources listed in the plan) found no published Rubin-specific forecast of PPN β, γ or solar J₂ from asteroid perihelion precession. FerroAstro already has the 1PN force models with free β and γ, the solar J₂ and Lense–Thirring terms and DE440; ferro-fidelity has merged least squares (its step 7), the ODE layer with variational equations (step 10, PRs #73–#81) and dual-number Jacobians (step 11, PRs #83–#90), which FerroAstro does not yet consume (only `ferro-fidelity-real` is pinned; the ADR-0020 adapter is not built).

MISSION.md lists "fitting a new ephemeris to observations" as a non-goal for now, "a later, separately scoped program". This ADR scopes one such program, limited to the orbits of selected asteroids: it fits no planetary ephemeris.

## Founder decisions (2026-12-21, questionnaire)
The founder gave these decisions in the maintainer session's questionnaires of 2026-12-21. The maintainer recorded them on PR #100 ([comment](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/100#issuecomment-7912197486), posted by the ptpi-builder App), and D-7 in a later comment on the same PR; the founder may confirm them there. They are not otherwise signed by the founder.
* **D-1 Start now, in parallel.** The design starts now, in parallel with ferro-fidelity's remaining steps and at lower priority than them ("In parallel now").
* **D-2 Form (NEA-Q1).** The design is an ADR with its own requirement family, `NEA` (this ADR and [NEA.md](../requirements/NEA.md)), outside the Mercury ladder like M7 and the Orekit lane. The long-form plan stays a strategy document.
* **D-3 MPC data terms (NEA-Q2).** MPC data are used **download-only**: each file is pinned by its SHA-256 checksum, never committed and never redistributed, and every use credits the IAU Minor Planet Center. (As first written, this ADR said "raw or derived", which went beyond the answer; D-7 settles what derived output may be published.)
* **D-4 Observations (NEA-Q3).** Every observatory is used; the observations of X05 are reported separately.
* **D-5 Radar (NEA-Q4).** Optical astrometry only; radar delay and Doppler are a later extension.
* **D-6 Output (NEA-Q5).** An open, reproducible pipeline and a technical report. A Rubin forecast of β, γ and J₂ is a separate later study.
* **D-7 MPC-derived outputs (2026-12-21, answer "Results yes, data no").** Fitted parameters, their uncertainties and covariances, residual statistics (counts, means, RMS, χ², per-observatory summaries) and digests **may** be published. The observations themselves, and per-observation residual tables or any other output from which the observations can be reconstructed, are **never** published.

## Decision Drivers
* The precession ladder's physics (1PN with free β, γ; solar J₂; Lense–Thirring) applies directly to NEAs, and the result is checkable against independent published solutions (JPL SBDB, ESA NEOCC).
* Rubin data reach the public only through the MPC; the MPC states its database is freely available but publishes no licence (plan §4).
* The evidence rule (ADR-0004, ADR-0015): every expected value is pre-registered with provenance before the code it tests.
* The degeneracy of β, J₂ and the Yarkovsky parameter A₂, and the bias that omitting solar Lense–Thirring introduces (plan §8, sources [20], [21]).

## Considered Options
1. An ADR with a requirement family, outside the ladder (chosen, D-2).
2. A strategy document only, each sub-step decided in its PR.
3. Folding the work into the Orekit lane's phase O10 (estimation). Rejected: O10 is sized for Earth satellites and comes after O3–O9 (OREKIT-PORT-PLAN.md); the benchmark needs a heliocentric subset much earlier, and the ladder crates stay free of Orekit-derived code (REF-006).

## Decision Outcome
Chosen option 1. The benchmark is a separately scoped program outside the ladder; no ladder milestone waits on it, and it changes no existing requirement.

### Goal and scope
1. **Benchmark.** Fit about 30 low-perihelion, high-eccentricity NEAs from MPC optical observations of every observatory (D-4), in three dynamical models: Newtonian; 1PN (PPN β = γ = 1, with solar Lense–Thirring); 1PN plus the solar quadrupole J₂. Every model also fits the Yarkovsky transverse parameter A₂. Every model declares its gauge (AGENTS.md rule 4) (NEA-003).
2. **Validation.** Reproduce the orbits and A₂ of JPL SBDB within k·σ_published (SBDB only, founder decision 2026-12-24; ESA NEOCC terms do not allow publishing its values), k fixed before any fit (NEA-004); report the relativistic signal as the χ² difference between the Newtonian and 1PN fits and as the shift in ω̇ against the analytic 1PN advance.
3. **Pipeline check.** A joint fit of β and J₂ over all objects, framed as validation of the pipeline against published bounds, not as a competitive bound.
4. **X05.** Every result is reported with and without the X05 observations, and the X05 residual statistics separately (NEA-005; statistics only, D-7).

Out of scope: discovery and linking; Rubin data other than what reaches the MPC; photometry; Kalman filtering; spacecraft; radar (D-5); a Rubin forecast (D-6).

### Object selection
A pre-registered vector file holds the designations and the rule, with SBDB values at a stated retrieval date, before any fit (NEA-001). Proposed rule (fixed in that file): perihelion distance q < 0.35 au; eccentricity e > 0.6; a numbered object with an arc of at least 20 years and at least 200 optical observations; at least one X05 observation at the retrieval date (used for ranking only, since D-4 uses every observatory; this ranking criterion is a maintainer design choice, not a founder decision); an A₂ value listed by SBDB. Capped at about 30 objects by arc length.

### Data policy (D-3, D-7)
* Each product (MPC observations per object as ADES 2022 XML; the MPC observatory-code table; the X05 dump only if needed; SBDB values; the star-catalogue debiasing table `debias_2018`, Eggl et al. 2020, with the Farnocchia et al. 2015 table named for comparison only; no NEOCC values, founder decision 2026-12-24) is a dated snapshot pinned by SHA-256 in `tests/data/MANIFEST.toml`. Each entry needs the founder's sign-off: the MANIFEST is part of the human-owned meta surface (ORG-011), and agent-taken pins await human confirmation (REF-001 notes).
* Files are fetched on demand, never committed (LIC-003), never redistributed, and never bundled in released artifacts (as DEP-017 requires for the JPL products).
* Published outputs (the report, vector rows, digests, the repository) contain only what D-7 allows: fitted parameters, uncertainties, covariances, residual statistics and digests; never the observations or per-observation residual tables (NEA-002).
* Every report, output and data-loading module that uses MPC data credits "the IAU Minor Planet Center" (NEA-002).
* JPL and ESA terms are checked per product before its entry is signed off.

### Evidence plan
* **Unit level:** light time, stellar aberration, gravitational deflection and topocentric positions each get pre-registered rows from an independent oracle: pyerfa 2.0.1.5 (`ab`, `ld`, `ldsun`), JPL Horizons observer ephemerides at pinned epochs, and closed forms for the iterated light time on a two-body case; tolerance a stated bound in mas per routine (NEA-006).
* **Observation model end to end:** predicted astrometric RA/Dec from SBDB's orbit against Horizons' astrometric RA/Dec for the same solution at pinned epochs; tolerance a few mas, calibrated on a pinned pilot set (NEA-006).
* **Fits:** the validation rows of NEA-004; the number of observations kept after outlier rejection as an exact count; χ² per model.
* **Reproducibility:** a digest of the fit outputs per object, in the style of ferro-fidelity's digest sets (NEA-006).
* **Oracle independence:** Horizons and SBDB are external truth (NEOCC dropped, founder decision 2026-12-24); pyerfa is the existing ERFA oracle; Orekit is not an oracle here unless the port lane reaches O10.

### Sub-steps
| Sub-step | Content |
|---|---|
| B0 | This ADR and the `NEA` family (this PR); founder decisions D-1…D-7 |
| B1 | Data pins (section "Data policy"), founder sign-off on each MANIFEST entry. Status: in progress. First pin `mpc-obscodes` (the MPC observatory-code table, snapshot of 2026-12-24), signed off by the founder 2026-12-23; `tools/fetch_jpl.py` sends the JSON body the MPC APIs require. The 26 per-object MPC observation snapshots (`mpc-obs-<designation>`, ADES 2022 XML) and the debiasing table `jpl-debias-2018` (Eggl et al. 2020) were taken on 2026-12-24 after the founder's B2 decisions, all 27 signed off by the founder 2026-12-24; SBDB values go into the NEA-001 vector file; no NEOCC values are used (founder decision 2026-12-24) |
| B2 | Object selection as a pre-registered vector file (NEA-001). Status: list approved by the founder 2026-12-24 ("Approve all 26 (Recommended)"; Phaethon, 2001 ME1 and 2005 UY6 flagged in the report) ([NEA-OBJECT-SELECTION-PROPOSAL.md](../strategy/NEA-OBJECT-SELECTION-PROPOSAL.md)): the rule applied to an SBDB query of 2026-12-24 yields 26 objects (`tools/nea_select.py`); the NEA-001 vector file is next. Validation uses SBDB only ("SBDB only (Recommended)", 2026-12-24); no NEOCC values are published. Debiasing: `debias_2018` ("2018 Gaia-era (Recommended)"), with the 2014 table named for comparison |
| B3 | Earth-orientation subset and observatory positions (from M7, ADR-0018, or the subset the benchmark needs) |
| B4 | Observation model: light time, aberration, deflection (vectors, then code) |
| B5 | ADES reader, weighting (Vereš et al. 2017; X05 `rms*`/`rmscorr` with a fitted inflation factor), debiasing, outlier rejection |
| B6 | Variational equations through the ferro-fidelity ODE adapter (ADR-0020), force-model Jacobians through `ferro-fidelity-dual`, the Yarkovsky A₂ force; FerroAstro pins the ferro-fidelity crates it uses at a full SHA (ADR-0017 item 2) |
| B7 | Batch least squares on `ferro-fidelity-lsq` with Gauss–Newton iteration |
| B8 | Fits of the selected objects in the three models; validation rows (NEA-003, NEA-004, NEA-005) |
| B9 | Joint β–J₂ fit as pipeline validation; the technical report (D-6), publishing only what D-7 allows |

The capability-gap table (what exists in FerroAstro and ferro-fidelity, what is missing, and the Orekit lane item that covers each) is in the plan, §5.

### Consequences
* Good: a reproducible, open orbit-determination pipeline built on the ladder's physics, checked against independent published solutions.
* Good: Rubin data used through their public route, with terms respected by construction (download-only, checksum pins, credit).
* Bad: it needs the Earth-orientation chain (M7) and the ferro-fidelity adapter before the first fit; sub-steps B3 and B6 carry that cost.
* Bad: the A₂ and orbit results reproduce published work; the contribution is the open pipeline and, later, a forecast.

### Confirmation
The NEA requirements are `draft`. Each moves forward only with its citing tests or inspection records, as the catalogue's lifecycle says (docs/requirements/README.md). The benchmark is confirmed when NEA-001…NEA-006 are `verified`.

### Clean room
This ADR and the plan were written from the scoping note's sources, this repository and the papers they cite; no REBOUND, REBOUNDx, ASSIST, Swiftest, GSL, Numerical Recipes or SOFA source and no Orekit source was read (AGENTS.md rule 7). The sub-steps follow the same rule: outside the Orekit port lane, nothing is derived from Orekit.

## Pros and Cons of the Options
* **ADR with a family (chosen):** decisions and requirements are traceable from the start; costs one registered prefix.
* **Strategy document only:** lighter, but decisions would be scattered over PRs and no requirement would trace them.
* **Part of O10:** one estimation stack eventually, but years later and with Orekit-derived code, which the ladder physics must not depend on.

## More Information
Long-form plan with the capability-gap table, data table, risks and sources: [NEA-BENCHMARK-PLAN.md](../strategy/NEA-BENCHMARK-PLAN.md). Key sources: Verma, Margot & Greenberg 2017 (arXiv:1707.08675); Hees et al. 2015 (arXiv:1509.06868); Greenberg et al. 2020 (arXiv:1708.05513); Fenucci et al. 2023 (arXiv:2311.10175); Farnocchia et al. 2015 (arXiv:1407.8317); Vereš et al. 2017 (arXiv:1703.03479); SITCOMTN-180 (https://sitcomtn-180.lsst.io/).
