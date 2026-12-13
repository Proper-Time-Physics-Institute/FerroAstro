---
status: proposed
date: 2026-12-13
decision-makers: maintainers (proposed; owner decisions on Q1, Q5 and Q8 of 2026-12-13, founder questionnaire)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# Lunar and tidal physics for DE440-class reproduction (M5)

Related: [ROADMAP](../strategy/ROADMAP.md) M5, [MISSION](../strategy/MISSION.md) rung 9, [COVERAGE-MAP](../strategy/COVERAGE-MAP.md) gaps 4 and 6, [#42](https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/42), ADR-0002/0017 (precision), ADR-0004 (vectors), ADR-0008 (integrators), ADR-0009 (oracles), CI-007, CI-010, DEP-007, DEP-008, DEP-017, LIC-003, NUM-007, NUM-008, PHY-002, PHY-018, PHY-023, REF-001, REF-002, REF-004, REF-006, OI-04, OI-24, OI-72, OI-73. New requirements: PHY-028…PHY-032 (all `draft`).

## Context and Problem Statement

M5 is "DE440 reproduction". Its exit criterion is "Residuals vs `de440.bsp` over 1550–2650 published; wall time vs Subbotin et al. 2023 reference" (ROADMAP, M5 row), and MISSION rung 9 is "Reproduce JPL DE440 from its header initial conditions, faster". CI-007 runs that reproduction weekly and publishes Mercury's position residuals and its ″/cy residual; no residual threshold has been set (CI-007 notes).

FerroAstro's N-body model has the point-mass EIH terms for every body, solar J₂ and Lense–Thirring on every body, the opt-in GM☉(t) of PHY-023, a geocentric Moon (NUM-008) and the DE440 asteroid, KBO and ring masses. DE440's force model has more than that. Park et al. (2021) list, for the Earth–Moon system:

- §3.2 (Eqs. 28–29): Earth zonal harmonics to degree 5 interacting with the point masses of the Moon, Sun, Mercury, Venus, Mars, Jupiter and Saturn; the lunar field to degree and order 6 interacting with the point masses of Earth, Sun, Mercury, Venus, Mars, Jupiter and Saturn; the indirect (reaction) acceleration of each point mass.
- §3.2 (Eqs. 30–34): lunar degree-2 coefficients that vary with time, computed from the time-varying lunar moment-of-inertia tensor.
- §3.3 (Eqs. 35–36): the acceleration of the Moon from tides raised on Earth by the Sun and by the Moon, with Love numbers k₂₀, k₂₁, k₂₂ and separate orbital and rotational time lags.
- §3.5 (Eqs. 40–41): solar radiation pressure on Earth and on the Moon.
- §2.4 and §4 (Eqs. 8–18, 42–58): the lunar mantle and fluid core orientations (Euler angles) and angular velocities, "integrated simultaneously with the orbital motion", driven by figure–point-mass torques, the lunar figure–Earth J₂ torque, the core–mantle torque, geodetic precession and the tidal and rotational distortion of the mantle with a time lag τₘ.
- §2.5 (Eqs. 20–26): Earth's orientation is not integrated. Its pole comes from the Vondrák et al. (2011) long-term precession, the 18.6-yr nutation term only, and two estimated frame offsets.

None of this exists in FerroAstro (COVERAGE-MAP gap 4: "no figure–figure or lunar libration"; the M5 items "have no requirement yet"). Without it the geocentric Moon cannot follow `de440.bsp`, and through the Earth–Moon barycentre definition r_E = r_EMB − r_M,geo/(1 + M_E/M_M) every geocentric-Moon error δ appears in Earth's barycentric position as about δ/82 (M_E/M_M ≈ 81.3 from the GM values of Park 2021 Table 2). What has to be built, how it enters the state, where its constants come from, what checks it, and how success is measured are the questions this ADR answers.

## Decision Drivers

* M5 reproduces DE440 from its own initial conditions and constants (REF-002). No DE440 output may enter the dynamics of the reproduction run.
* Clean room (DEP-008, AGENTS.md rule 7): the model comes from the published papers only. ASSIST (GPL-3) implements a DE440-like model; its source is not consulted, nor REBOUND/REBOUNDx source. No SOFA; ERFA (BSD-3) only by the DEP-009 porting rules.
* No hand-typed constants and no committed `header.440` value (REF-002, #22). No unverified or inferred value becomes a test oracle (PHY-018, AGENTS.md rule 8).
* JPL and NAIF files are fetched on demand, SHA-256-pinned, never committed (REF-001, LIC-003, DEP-017).
* Existing results stay unchanged by default: every new term is off unless selected, and with it off the output is bit for bit the current one (the PHY-023 pattern).
* Bounds are pre-registered in `tests/vectors/` before the measured run (ADR-0004, TST-002), and nothing in this ADR invents a target number.

## Considered Options

**D1. Scope of the DE440 model in M5**
* (a) The whole DE440 Earth–Moon model of Park 2021 §§2.4–2.5, 3.2–3.3, 3.5 and 4, built in stages (chosen).
* (b) Translational terms only (fields, Earth tides, SRP), with the lunar orientation driven from the DE440 libration angles.
* (c) No new physics; M5 publishes residuals with the Moon as a known gap.

**D2. Lunar orientation in the state**
* (a) Mantle and core Euler angles in the same integrated system as the orbits, as second-order variables (chosen).
* (b) A separate first-order rotational integration iterated against the orbits.
* (c) Orientation from the DE440 libration Chebyshev series (kinematic; diagnostic only, see D1).

**D3. Time-delayed quantities (tidal lags)**
* (a) A Taylor expansion of the lagged geometry about the current epoch, at an order fixed by a test against a two-pass reference (chosen).
* (b) Interpolation in the integrator's history or dense output.

**D4. Source of the model constants**
* (a) `header.440` GROUP 1041 at run time for every constant it holds, with committed metadata only, and cited papers for the rest (chosen).
* (b) A committed constants table transcribed from Folkner et al. 2014 and Park et al. 2021.

**D5. Oracles**
* (a) DE440 itself (positions from `de440.bsp`, libration angles from the DE440 files and the NAIF lunar binary PCK), analytic and conservation checks, and Orekit for the static spherical-harmonic acceleration only (chosen).
* (b) Additionally a GPL N-body oracle carrying a DE440-like Earth–Moon model.

**D6. Precision**
* (a) NUM-007 mixed mode: state, sums and coefficients in the propagation's `Real` (double-double in ephemeris mode), new forces and torques in f64 (chosen).
* (b) f64 throughout.
* (c) Double-double throughout, forces included.

## Decision Outcome

### Owner decisions of 2026-12-13

The owner answered the open questions of this ADR on 2026-12-13 (founder questionnaire):

- **Q1, yes.** PHY-028…PHY-032 are a precondition for M5's exit. They are on M5's key list in the ROADMAP ("Key-list changes").
- **Q5, yes.** The DE430 ASCII header is pinned by SHA-256 as product `de430-header` (`header.430_229`) in `tests/data/MANIFEST.toml`. It is fetched on demand and never committed, like the other JPL files. It serves the DE430-constants tide check against Folkner 2014 (D5, PHY-029) and the header-name mapping check (D4, PHY-031).
- **Q8, yes.** NAIF's lunar binary PCK is pinned the same way, as product `naif-moon-pa-de440-bpc`, and serves as a second libration oracle (D5, PHY-032). Its name and URL were confirmed from NAIF's public `generic_kernels/pck/` listing on 2026-12-13: `moon_pa_de440_200625.bpc` at https://naif.jpl.nasa.gov/pub/naif/generic_kernels/pck/moon_pa_de440_200625.bpc. Retrieved 2026-12-13, it is 12 863 488 bytes, sha256 `60cd55aa401ea2ea97360636f567554bfe4e37bb829f901b4460a455dfaf783f`, server Last-Modified 2021-06-26. Its comment file says it holds "high-accuracy lunar orientation data from … DE440" for the DE440 principal-axes frame over 1549 DEC 31 to 2650 JAN 25, to be used with the frame kernel `moon_de440_200625.tf`.
- **Q2, Q3, Q4, Q6 and Q7** are open items OI-86…OI-90 in [OPEN-ITEMS.md](../requirements/OPEN-ITEMS.md).

### D1. Scope (option a)

**In scope for M5** (each maps to a requirement):

| # | DE440 component (Park 2021) | Requirement |
|---|---|---|
| 1 | Earth zonal harmonics J₂…J₅ with the J₂ time dependence the header carries, × point masses Moon, Sun, Mercury, Venus, Mars, Jupiter, Saturn, with the indirect acceleration (§3.2, Eqs. 28–29) | PHY-028 |
| 2 | Earth pole: Vondrák 2011 precession, 18.6-yr nutation term, frame offsets Φx, Φy (§2.5, Eqs. 20–26) | PHY-028 |
| 3 | Lunar field to degree and order 6 × point masses Earth, Sun, Mercury, Venus, Mars, Jupiter, Saturn, in the integrated mantle (principal-axis) frame, with the indirect acceleration (§3.2) | PHY-028 |
| 4 | Solar radiation pressure on Earth and on the Moon (§3.5, Eqs. 40–41) | PHY-028 |
| 5 | Tides raised on Earth by the Sun and by the Moon, acting on the Moon, with k₂₀,E, k₂₁,E, k₂₂,E, orbital lags τ′ⱼ and rotational lags τⱼ (§3.3, Eqs. 35–36) | PHY-029 |
| 6 | Lunar mantle and core orientation and angular velocity, integrated (§2.4 Eqs. 8–18; §4.1) | PHY-030 |
| 7 | Lunar torques: figure × point masses Earth, Sun, Mercury, Venus, Mars, Jupiter, Saturn (Eq. 56); lunar figure × Earth J₂ (Eq. 57); core–mantle (Eq. 58); geodetic precession (§4.1) | PHY-030 |
| 8 | Lunar tides and spin distortion: mantle inertia distorted by Earth and by rotation with lag τₘ, Love number k₂,M (§4.2, Eqs. 54–55), and the resulting time-varying lunar degree-2 field acting on the orbits (Eqs. 30–34) | PHY-030 |
| 9 | Every constant of rows 1–8 from the header or a cited paper, with symbol, unit and provenance | PHY-031 |
| 10 | Published Moon, Earth and libration residuals against DE440 with a per-component ablation | PHY-032 |

**Out of scope for M5** (explicitly):
- An SPK writer and Chebyshev fitting. M5 publishes residual reports (CI-007), not a kernel. If the maintainer wants the reproduction published as a kernel, that needs its own ADR and requirement (COVERAGE-MAP gap 6).
- Any fit to observations or estimate of a parameter (MISSION non-goal). Every DE440 parameter is taken as given.
- The lunar-laser-ranging observation model of Williams & Boggs 2020: station and retroreflector coordinates, displacement Love numbers h₂ and l₂, station tides, UT1 and polar motion, and the empirical libration terms that IOM lists as solution parameters, unless a primary source shows them in the DE440 integration (Q6, OI-89).
- Integrating Earth's rotation, a full nutation series, and the TT − TDB time ephemeris of Park §2.3. DE440 integrates none of these as dynamics (§2.5; the TT − TDB item has no coefficients in the DE440 files). This also answers ADR-0018's "M5 link" question: DE440's Earth pole uses the Vondrák long-term precession and the 18.6-yr nutation term only, so M5 does not need ADR-0018's IAU 2006/2000A chain (M7).
- Earth tesseral harmonics and Earth zonals beyond J₅, the lunar field beyond degree 6, solar J₃ and J₄, and figure interactions with Uranus, Neptune, Pluto, asteroids or KBOs. Park 2021 §3.2 lists none of them.
- Tides raised by the Sun on the Earth's barycentric motion (Park §3.3: "not considered"), tides on other bodies, and general spherical-harmonic fields of degree and order n (COVERAGE-MAP gap 4, outside M5).
- A translational figure–figure force. Park 2021 gives the figure–figure interaction only as a torque (Eq. 57); a force term is added only if a primary source shows DE440 uses one (Q7, OI-90).
- DE441 (no core–mantle damping, longer span). It belongs to ROADMAP "Later".
- `anise` (OI-72) is unaffected.

**Staging.** (1) Translational terms (rows 1–5) with the lunar orientation taken from the DE440 libration angles. This stage is labelled a **kernel-driven diagnostic**: it isolates translational errors but is never reported as the reproduction. (2) The integrated lunar orientation (rows 6–8), first with the orbits taken from `de440.bsp` (an orientation-only diagnostic), then coupled. (3) The full model from header initial conditions, which is the M5 result.

### D2. State vector (option a)

The integrated state gains the lunar mantle Euler angles (φₘ, θₘ, ψₘ) and the core Euler angles (φ_c, θ_c, ψ_c) as six second-order variables, alongside the existing translational state. Their "velocities" are the Euler-angle rates. The mantle and core angular velocities ωₘ and ω_c, which the torque equations use (§4.1), are computed from the angles and their rates through Eqs. 12–18, and the angle accelerations follow from ω̇ₘ and ω̇_c by differentiating those relations. This keeps the existing `SecondOrderSystem` interface of IAS15, ABM and IRK16 (ADR-0008) and the bitwise checkpoints of CI-010. The header gives the angles and the angular velocities at JDEPOC; the initial angle rates are computed from them by the same relations.

**Angle rates, not ω (review of 2026-12-13).** Park 2021 integrates the angular velocities ωₘ and ω_c (§4.1) and obtains the angles from Eqs. 12–18. D2 integrates the angles with their rates as velocities instead. The two forms are mathematically equivalent and differ numerically at truncation and round-off level. FerroAstro chooses the angle-rate form:
- **Mantle.** ωₘ comes from the inverse of Eqs. 12–14: ωₘ,x = φ̇ₘ sin θₘ sin ψₘ + θ̇ₘ cos ψₘ, ωₘ,y = φ̇ₘ sin θₘ cos ψₘ − θ̇ₘ sin ψₘ, ωₘ,z = ψ̇ₘ + φ̇ₘ cos θₘ. The angle accelerations come from differentiating Eqs. 12–14 with ω̇ₘ from §4.1.
- **Core.** The conversion inverts Eqs. 15–18, which pass through ω†_c and the mantle angles. It is derived with the code and checked by PHY-030's round-trip clause (1).
- **Comparison.** The header gives ω at JDEPOC, so the initial rates are converted once. The DE440 libration item stores angles, so the oracle comparison needs no conversion.

The rotational and translational equations are coupled in each force evaluation: the lunar field and the torques use the current angles; the orbits use the current, distorted lunar degree-2 field. The angle relations are singular at θ = 0; DE440's θₘ and θ_c stay far from it, and a guard refuses the state when |sin θ| falls below a threshold set with the code.

Under option (b) the Moon's orbit and orientation would disagree inside each iteration, and the coupling through the time-varying degree-2 field is strong. Option (c) is the diagnostic of D1 stage 1.

### D3. Time lags (option a)

DE440 evaluates the Earth tide with the tide-raising body's position at t − τ′ⱼ and Earth's rotation advanced by θ̇τⱼ (Eq. 35), and the lunar distortion with the Earth position and ωₘ at t − τₘ (§4.2). Some orbital lags are negative, so the "delayed" point lies in the future and history interpolation alone cannot supply it. FerroAstro evaluates the lagged geometry by a Taylor expansion in the lag about the current epoch, from the state and the derivatives available in the same evaluation. No history buffer is added, which keeps checkpoints and integrator independence intact.

The expansion order is not chosen here, and **its feasibility is unquantified**. The semidiurnal orbital lag is −0.1 d in DE430 (Folkner 2014 Table 10) and about twice that in magnitude in DE440, roughly 0.05 rad of lunar orbital motion. Whether a low-order expansion is accurate enough over such a lag is to be measured, not assumed.

The order and its error are fixed by a pre-registered test against a **two-pass reference**:
- **Pass 1** integrates the full model once and stores its dense output over the whole span, including epochs after each evaluation point, so negative lags are covered.
- **Lag-level check.** At sampled epochs of the pass-1 trajectory, the lagged geometry is computed in two ways from the same trajectory: by the Taylor expansion about t (the code under test), and by evaluating the stored dense output at t − τ. That second route is the integrator's interpolant (NUM-010) evaluated at a time, not an expansion in τ, so it shares no code with the Taylor expansion. Pass 1 may itself use the Taylor terms: both routes read the same trajectory, so the difference isolates the expansion error, whatever the trajectory's accuracy.
- **Pass 2** reruns the model with the lagged states taken from pass 1's dense output. The pass-1/pass-2 difference gives the effect on the trajectory.

Both bounds are written into the vectors before the comparison is run (PHY-029, PHY-030). Option (b) remains the fallback if no order meets the bounds.

### D4. Constants (option a)

- Every constant the header holds is read at run time from the SHA-256-pinned `header.440` GROUP 1041 through the existing parser (REF-002). This covers the lunar initial orientation and angular velocities (PHI, THT, PSI, OMEGAX/Y/Z, OMGCX/Y/Z, PHIC, THTC, PSIC), Earth (RE, J2E…J5E, J2EDOT, J2ET2, K2E0…K2E2, TAUE0…TAUE2, TAUER1, TAUER2, ROTEX, ROTEY, DROTEX, DROTEY) and the Moon (AM, K2M, TAUM, LBET, LGAM, IFAC, COBLAT, KVC, J2M and the C/S coefficients to degree 6).
- `crates/ferroastro-constants/data/de440-metadata.toml` (names, units, symbols, citations, no values) gains an entry for each constant the model uses. Today it catalogues 23 constants, none of them lunar or Earth-figure.
- Park 2021 does not tabulate these constants. Their symbols and units come from **Folkner et al. 2014 Tables 7, 10 and 11** (pp. 49–51), which list the same quantities for DE430 with units: Euler angles in rad and angular velocities in rad/day, time lags in days, ROTEX/ROTEY as rotations at J2000.0 in arcseconds and DROTEX/DROTEY in ″/yr, J2EDOT in yr⁻¹, AM in km, KVC as k_v/C_T in rad/day. The mapping from header name to symbol is **inferred**: the DE430 header values equal the values printed in those tables for every name checked, except TAUE1 (Q2, OI-86). The DE430 header is https://ssd.jpl.nasa.gov/ftp/eph/planets/ascii/de430/header.430_229 (8439 bytes, server Last-Modified 2013-07-12), sha256 `6dbc92bfd08b49de8bd6c5c6b3397a66b3c5b89243b6d14c0a86d05d5d4f4ac8`, pinned as product `de430-header` in `tests/data/MANIFEST.toml` (retrieved 2026-12-13; it equals the copy used for the comparison). Each metadata entry records that basis and says "inferred" until the maintainer accepts the mapping.
- Constants not in the header come from a cited paper with page and equation, in a vectors file with provenance: the SRP factors ε_E,srp and ε_M,srp (Park 2021 §3.5 text), the Ω, Δψ, Δε and mean-obliquity expressions (Eqs. 20–24), and the Vondrák et al. 2011 polynomials (from the paper, or from ERFA's long-term-precession routines under DEP-009).
- Values the sources do not give are **not invented**; they are open items (OI-87, OI-88), and the term that needs them is not asserted until they are resolved.
- Every inferred convention (J2ET2, the header-name mapping) is labelled "inferred" wherever it is named, as PHY-023 does for GMSDOT, and is never an oracle.

Option (b) is rejected because it breaks REF-002 and #22.

### D5. Oracles (option a)

- **Positions:** `de440.bsp` through FerroAstro's reader and jplephem 2.24 (REF-001, REF-004): geocentric Moon (NAIF 301 relative to 399), Earth and the Earth–Moon barycentre.
- **Libration angles:** the DE440 files already pinned in `tests/data/MANIFEST.toml` (`ascp01550/01950/02550.440` and `linux_p1550p2650.440`) carry the lunar libration Euler angles as a Chebyshev item (header.440 GROUP 1050: three components). `testpo.440`'s libration points are skipped today (REF-001 notes). FerroAstro reads that item and checks its reader against `testpo.440`'s libration points with testeph's threshold, and against jplephem 2.24's binary-PCK reader on NAIF's lunar PCK derived from DE440, `moon_pa_de440_200625.bpc` (name and URL confirmed 2026-12-13; owner decision on Q8). Whether its angles equal the DE file's libration item is to be measured. The PCK is pinned as product `naif-moon-pa-de440-bpc` in `tests/data/MANIFEST.toml`, fetched on demand and never committed like every JPL product (REF-001, LIC-003, DEP-017; the MANIFEST is human-owned). Redistribution terms stay a deferred legal item.
- **Analytic and conservation checks**, which need no external code:
  - zonal accelerations against closed forms for each degree;
  - momentum balance of the direct and indirect figure terms;
  - with all lags and dissipation off, conservation of the total angular momentum (orbital, mantle and core) and of energy in an isolated Earth–Moon system;
  - with lags on, the sign of the secular energy and angular-momentum transfer;
  - free precession of an axisymmetric rigid Moon against its closed form;
  - Euler-angle and rotation-matrix round trips (Eqs. 8–18).
- **Orekit 13.1.9** (REF-006) only where it has the model: the static spherical-harmonic acceleration of a point mass in a field given by the header's coefficients (Holmes–Featherstone with a constant provider), for the Earth zonals and the lunar field, at sampled positions in the body frame. Orekit's solid tides are the IERS 2010 satellite model, not DE440's time-delay model, and Orekit has no lunar libration dynamics, so it is not an oracle for PHY-029 or PHY-030.
- **A DE430-constants run as a tide check (owner decision on Q5, 2026-12-13).** Folkner 2014 (p. 15) gives the tidal acceleration in lunar mean longitude (−25.82 ± 0.03 ″/cy²) and the recession rate (38.08 ± 0.04 mm/yr) for DE430, with a conversion uncertainty "as large as 0.5 percent". Running the same model with the DE430 header constants and comparing would check the tide model against a published model property. `header.430_229` is pinned as product `de430-header`, and the tolerance is pre-registered.

Option (b) is rejected: no permissive or GPL oracle with DE440's Earth–Moon model and time-delay tides is pinned, and adding one would be a new GPL container (ADR-0009) for a model that DE440's own output already tests end to end.

### D6. Precision (option a)

The rotational state follows the propagation's `Real` (DEP-007). In ephemeris mode it is double-double like the translational state; all new forces and torques are evaluated in f64, which is NUM-007's mixed scheme. A pre-registered check compares the mixed run with an all-double-double run over a short span (as NUM-007's 40-yr Mercury check does) and reports the Moon position and libration-angle round-off. Option (b) is kept as the PR-tier configuration. Option (c) is a reference only, because its cost would erase the M5 wall-time comparison.

### Success against the M5 exit criteria

The M5 exit criterion (ROADMAP) asks for residuals against `de440.bsp` over 1550–2650 to be **published**, and for wall time against Subbotin et al. 2023. It sets no residual threshold, and neither does CI-007. This ADR keeps that: PHY-032 requires publishing, not a pass value. It also requires:

- **Report content:** the maximum and RMS geocentric-Moon position residuals (radial, along-track, normal), Earth and Earth–Moon barycentre residuals, and the libration-angle residuals (as angles and as displacement at the lunar reference radius), over 1550–2650, from header initial conditions.
- **Ablation:** a table with each in-scope component switched off in turn, so that every component's size is measured, not assumed.
- **Pre-registration:** regression bounds written into vectors from a short-span measurement (for example 10 and 100 years) **before** the full-span run, as PHY-023 did. A failed bound is reported, not loosened.
- **Wall time:** the M5 wall-time comparison states which force model was timed. The Subbotin et al. 2023 benchmark is a 40-yr EIH run (NUM-024), and the lunar model adds cost that a fair comparison must name.

### Risks and the residual budget

No accuracy target is claimed. What the sources allow:

- **DE440 is a fit, not a truth.** Its LLR rms residuals for 2015–2020 are 1.0 to 1.1 cm (Williams & Boggs 2020, §1). A reproduction can at best match DE440's integration, not its fit to data.
- **Sensitivity is high far from the data.** DE440 and DE441 differ only in the core–mantle damping, yet the Moon differs by "~10 meters 100 years from the present and growing quadratically" (JPL planets README, 2020-12-21), and by less than 2 m over 1970–2020 (Park 2021 §1, Fig. 1). Any small difference in the tide or rotation model will likewise grow about quadratically toward 1550 and 2650. JDEPOC (1969) is about 4.2 centuries from 1550 and 6.8 from 2650.
- **Order of magnitude, derived here, not a target.** A fractional difference ε in the modelled tidal acceleration (−25.82 ″/cy² for DE430, Folkner 2014) shifts the Moon along-track by roughly ε·|ṅ|·T²·(½ or 1, depending on the convention of ṅ) at T centuries from the epoch. Folkner's 0.5 % conversion uncertainty at T = 6.8 cy gives about 3–6″, that is several km to about 10 km at the Moon, or tens to about 130 m in Earth's barycentric position via the δ/82 factor.
- **The planets have their own open residuals:** Mars along-track +52 m with GM☉(t) on; Saturn 587 m at 30 yr; asteroid initial conditions (OI-24) (#42). This ADR does not address them, and the ablation must keep them separate from the lunar terms.
- **Inferred conventions:** J2ET2, the header-name mapping, GMSDOT (OI-04).
- **Model text gaps:** OI-87, OI-88 and OI-90 can each leave a residual that no measurement here can attribute. They are reported as such.
- **Cost:** the figure, tide and torque terms add work to every force evaluation, concentrated on the Moon and Earth. The cost is to be measured in NUM-024's harness, not assumed.

### Consequences

* Good, because M5 gains a lunar and Earth model with a written scope, and every component has a requirement, an oracle and a measured size (ablation).
* Good, because no DE440 output enters the reproduction run. The kernel-driven stage is labelled a diagnostic.
* Good, because the constants stay in the pinned header, with the symbol and unit basis recorded and the inferences labelled.
* Bad, because the Moon's state grows by six second-order variables and the force model by terms that only the Moon and Earth use. Cost and code size grow, and the ABM step choice may need revisiting for the libration (period about one month, like the orbit).
* Bad, because several model details are not in the public papers (OI-86…OI-90). Those components can only be checked against DE440's output, end to end.
* Neutral: the Mercury ladder (PHY-001…PHY-019) is unaffected. Its scenarios never select these terms, and their digests stay byte-identical.

### Confirmation

PHY-028…PHY-032 tests, once the code lands:
- default-off bit-identity for every term;
- the analytic, conservation and Orekit checks of D5;
- the libration-reader checks against `testpo.440` and the NAIF PCK;
- the two-pass lag check of D3;
- the mixed-versus-double-double check of D6;
- the metadata-consistency test covering every constant the model uses (PHY-031);
- the CI-007 report with the ablation table (PHY-032).

`trace.py --check` keeps the requirement IDs consistent.

## Pros and Cons of the Options

### D1 (a) full model, staged (chosen)
* Good, because it is the only option that reproduces DE440 from its own initial conditions.
* Bad, because the rotational model is the largest and least-documented part.

### D1 (b) translational only, orientation from the kernel
* Good, because it is smaller and already removes the largest lunar orbit errors.
* Bad, because DE440 output drives the dynamics, so it is not a reproduction. It stays as diagnostic stage 1.

### D1 (c) no new physics
* Good, because it costs nothing.
* Bad, because the geocentric Moon cannot follow DE440, and Earth inherits about 1/82 of the error.

### D2 (a) second-order angles in one system (chosen)
* Good, because the integrator interface stays as it is, and the coupling is exact within each step.
* Bad, because the angle relations need the θ guard, and ω has to be reconstructed in each evaluation.

### D2 (b) separate first-order integration, iterated
* Good, because each part stays simple.
* Bad, because the coupling is approximate between iterations, and a first-order integrator path has to be added.

### D3 (a) Taylor expansion checked against a two-pass reference (chosen)
* Good, because it handles negative lags, works with every integrator and adds no checkpoint state.
* Bad, because its accuracy has to be shown by test rather than being exact by construction.

### D3 (b) history or dense-output interpolation
* Good, because it is exact to integration order for positive lags.
* Bad, because it cannot serve negative lags, and it ties the model to one integrator's history.

### D4 (b) committed table
* Bad, because it breaks REF-002 and #22 and adds transcription risk.

### D6 (b) f64 throughout, (c) double-double throughout
* (b) Good, because it is the fastest. Bad, because it gives up NUM-007's round-off margin over 1100 yr.
* (c) Good, because it has the least round-off. Bad, because it costs several times more and its forces are not what NUM-007 specifies.

## Open questions for the maintainer

All eight were answered or moved to open items on 2026-12-13 (see "Owner decisions of 2026-12-13").

- **Q1** Is the full Earth–Moon model a precondition for the M5 exit? **Yes** (owner, 2026-12-13): PHY-028…PHY-032 are on M5's key list.
- **Q2** TAUE1: Folkner 2014 Table 10 prints the DE430 orbital diurnal lag τ′₁ as −0.0044 d, but the DE430 header's TAUE1 is ten times larger in magnitude. Which is the misprint? **OI-86.**
- **Q3** Earth's rotation rate θ̇ in Eq. 35 and the lunar mean motion n in Eq. 54 are given by no source. **OI-87.**
- **Q4** The J2ET2 convention, the meaning of PSIDOT, and whether the header's C21M, S21M, S22M and C22M enter the dynamics. **OI-88.**
- **Q5** Pin `header.430` for the DE430 tide check? **Yes** (owner, 2026-12-13): product `de430-header`.
- **Q6** Are the empirical LLR libration terms part of DE440's integrated librations? **OI-89.**
- **Q7** Does DE440 apply a translational figure–figure force beyond the Eq. 57 torque? **OI-90.**
- **Q8** Pin the NAIF lunar binary PCK as a second libration oracle? **Yes** (owner, 2026-12-13): `moon_pa_de440_200625.bpc`.

## More Information

Sources. Clean room: published papers and JPL/NAIF public documents only. The PDFs were read in full for the sections cited.
* R. S. Park, W. M. Folkner, J. G. Williams and D. H. Boggs, "The JPL Planetary and Lunar Ephemerides DE440 and DE441", AJ 161, 105 (2021), doi:10.3847/1538-3881/abd414. PDF sha256 `96c3945d…34f68ee0`. §§2.4, 2.5, 3.2, 3.3, 3.5 and 4.
* W. M. Folkner, J. G. Williams, D. H. Boggs, R. S. Park and P. Kuchynka, "The Planetary and Lunar Ephemerides DE430 and DE431", IPN Progress Report 42-196 (2014). PDF sha256 `76df7694…3ed196f`. §§III–IV (pp. 11–17) and Tables 7, 10, 11 (pp. 49–51).
* J. G. Williams and D. H. Boggs, "The JPL Lunar Laser Range Model 2020", JPL IOM 335N-20-01 (2020-12-16). PDF sha256 `68947c08…a400ee709a`. §1 and §4.
* JPL Solar System Dynamics, planets README "Export Information" (2020-12-21), sha256 `f26b0a8f…f7c08daa`.
* J. Vondrák, N. Capitaine and P. Wallace, "New precession expressions, valid for long time intervals", A&A 534, A22 (2011). Cited by Park 2021; **not read** for this ADR.
* J. G. Williams and D. H. Boggs, "Secular tidal changes in lunar orbit and Earth rotation", Celest. Mech. Dyn. Astr. 126, 89 (2016). Cited by Park 2021 §3.3 for the tide model; **not read** for this ADR.
* D. H. Eckhardt, "Theory of the libration of the Moon", Moon and Planets 25, 3 (1981). Cited by Park 2021 for Eq. 57; **not read**.
