---
status: proposed
date: 2026-12-25
decision-makers: founder (request and V-1 to V-4, 2026-12-25; V-5 to V-9, W-1 to W-3, X-1, X-2, Y-1 to Y-4 and Z-1 to Z-3, 2026-12-26; the EOP source roles, the SGP4 tolerances and the C2 reading incident, 2026-12-28; questionnaire answers to the maintainer session)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# An ISS clock-comparison viewer: proper time on the ISS against a ground clock over a laser link

Related: [ADR-0004](0004-test-vector-provenance-format.md) (vector provenance), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md) (oracles, data pins), [ADR-0015](0015-evidence-gated-merges.md) (evidence-gated merges), [ADR-0016](0016-comparison-models.md) (comparison models), [ADR-0018](0018-earth-orientation-in-ferroastro-erfa.md) (M7 Earth orientation), [ADR-0021](0021-orekit-port.md) (Orekit port lane); [docs/viewer/DESIGN.md](../viewer/DESIGN.md) (the existing orbit viewer, API-004); PHY-022 (three-clock diagnostic), PHY-024…PHY-027 (Earth orientation), DEP-017 (data pins); requirement family [CLK](../requirements/CLK.md).

## Context and Problem Statement
The founder asked on 2026-12-25 (verbatim): *"I want an orbital viewer that can show an atomic clock on the iss with a communication downlink cone that a laser comm terminal can do a comparison of the atomic clock onboard the iss and on the ground"*.

This is the measurement of ESA's Atomic Clock Ensemble in Space (ACES). ACES installed a cold-atom caesium clock (PHARAO) and a hydrogen maser on the ISS in 2025. It compares them with ground clocks over a microwave link and over the optical European Laser Timing (ELT) link, which uses ground satellite-laser-ranging (SLR) stations such as Wettzell and Graz ([1]–[4]). The clock on the ISS runs slow against a ground clock by about 24 µs per day. That is the sum of the velocity time dilation (about −28 µs/day) and the gravitational blueshift relative to the geoid (about +4 µs/day); the derivation is below. Each term is a proper-time effect, so the viewer is a natural Proper-Time Physics instrument.

FerroAstro already has most of the pieces:
- the time scales TT, TCG, TAI, UTC and TDB (`ferroastro-time`, and the `tttcg`/`tcgtt` routines with `L_G` in `ferroastro-erfa`);
- the IAU 2006 precession matrix (`ferroastro-erfa::pmat06`);
- typed frames and rotations (`ferroastro-frames`);
- a central-body J₂ force (`ferroastro-forces`, the oblateness rung);
- the propagator, with an opt-in clock accumulator (`ferroastro-propagate::clocks`, PHY-022);
- the pinned USNO leap-second and EOP files (FA #105, signed off 2026-12-23);
- an orbit viewer built as a no-import wasm32 module with a plain-JS page (`ferroastro-viewer`, API-004).

Several pieces are missing:
- **Earth orientation** (nutation, the Earth rotation angle, polar motion, the full GCRS ↔ ITRS chain). This is milestone M7 (ADR-0018), and its port waits on its vector PRs.
- **A geocentric low-Earth-orbit force set.** The existing J₂ rung is written for the Mercury ladder's central body. Drag and higher zonal terms are absent.
- **Station coordinates.**
- **The laser-link geometry and time-transfer terms.**
- **A 3D globe page.**

## Founder decisions (2026-12-25, questionnaire)
The founder gave these answers in the maintainer session's questionnaire of 2026-12-25. They are recorded here by the maintainer and not otherwise signed by the founder.
* **V-1 Platform.** "Web 3D page (Recommended)": an interactive browser page (first planned as a private artifact; with Y-1 to Y-3 it is the local page of an app). Its physics comes from FerroAstro and ferro-fidelity, either as exported data or compiled to wasm.
* **V-2 Orbit.** "FerroAstro propagator": the ISS orbit is propagated by FerroAstro's force models from an initial state. The source of that state is open (V-5).
* **V-3 Clock model.** "Full relativistic (Recommended)". The model includes gravitational redshift with J₂, velocity dilation, the Sagnac and light-time terms of the laser link, and Earth rotation. Each term is shown separately with a stated accuracy.
* **V-4 Ground and cone.** "ACES-style stations (Recommended)": real ACES/ELT laser-ranging stations (the option text said "for example Wettzell and Grasse"; Grasse was later found to be a T2L2 site, not ELT, and is shown labelled, W-3) from public coordinates. The cone shows the terminal's field of view and elevation mask, with passes and link windows highlighted.

## Founder decisions (2026-12-26, questionnaire)
The founder answered V-5 to V-9 on 2026-12-26. The answers are recorded here verbatim; most are not the option this ADR first recommended, and the design below follows them.
* **V-5 ISS initial state.** "TLE at epoch". The initial state comes from a two-line element set (TLE), evaluated by a clean-room SGP4 at its epoch and converted to an osculating GCRS state for FerroAstro's propagator (§2).
* **V-6 Earth orientation.** "Port M7 first". The viewer depends on milestone M7 (ADR-0018): the ERFA Earth-orientation port (nutation, the Earth rotation angle, polar motion, the CIO-based GCRS ↔ ITRS chain) with the pinned EOP. There is no interim chain; M7 comes first in the plan (§5).
* **V-7 Drag.** "Full model later". The first release has no drag. A full atmosphere model (NRLMSISE-class) is a later step with its own ADR. The page shows the data age and the error budget (§2); with X-1 the orbit is fitted on each run of the app rather than re-initialised.
* **V-8/V-9 Globe and scope.** "three.js; all ELT stations". The globe is three.js (MIT), loaded from cdnjs at a pinned version, and the first release shows every ELT ground station (§3, §4).

## Founder decisions (2026-12-26, third questionnaire)
A refuting check of this ADR showed that a TLE state taken at its epoch carries a velocity error of about 1 m/s, which alone gives δa ≈ 1.8 km and about 260 km/day of along-track error, far more than drag. The founder answered two follow-up questions on 2026-12-26, recorded verbatim:
* **X-1 Initial state.** "Fit to an SGP4 arc (Recommended)". FerroAstro's orbit is fitted by least squares to SGP4 positions over about one day, instead of starting from the SGP4 state at the TLE epoch (§2).
* **X-2 Refresh.** "Republish results daily (Recommended)". A daily job on the host would fetch the TLE, run the whole computation and republish the private page with derived results only. **Replaced by Y-1 to Y-3** (below).

## Founder decisions (2026-12-26, fourth questionnaire)
On the follow-up questions about publishing, the founder answered on 2026-12-26, recorded verbatim. These answers replace X-2's daily republish job and the private artifact page.
* **Y-1 Form.** "I want it to be proper web-app kept in github for others with repo access to download and run".
* **Y-2 Repository.** "Add it to ptpi/relativistic-dynamics repo", that is the private repository `Proper-Time-Physics-Institute/relativistic-dynamics`.
* **Y-3 Architecture.** "Rust server + browser UI (Recommended)": one Rust binary, run with `cargo run`. Each run fetches the CelesTrak TLE itself, so nothing is redistributed. It runs SGP4, the arc fit, the propagation, the link windows and the clock terms with FerroAstro and ferro-fidelity (both public, pinned by git rev), and serves a local three.js page on localhost.
* **Y-4 Host.** "This host (Recommended)": any scheduled job runs on the maintainer's host. With Y-3, the app itself needs no scheduled job.

X-1 (fit to an SGP4 arc) stands. X-2's "republish results daily" is replaced by Y-1 to Y-3: each user runs the app and gets results for the latest TLE.

## Founder decisions (2026-12-26, fifth questionnaire)
The founder answered the three questions left open by Y-1 to Y-4 on 2026-12-26. They are recorded verbatim.
* **Z-1 App licence.** "Apache-2.0 (Recommended)". The app is licensed Apache-2.0, like FerroAstro, with SPDX headers and a LICENSE file in `apps/iss-clock-viewer/`. The vendored three.js keeps its MIT licence, with its notice.
* **Z-2 App CI.** "Small workflow (Recommended)". One small workflow in relativistic-dynamics runs fmt, clippy, the tests and cargo-deny for `apps/iss-clock-viewer` on push and pull request. The repository is private, so the workflow may use the self-hosted Tower runners.
* **Z-3 Station coordinates.** "Commit if allowed". The derived station coordinates are committed only after the C3 ILRS terms check finds that allowed. Until then the app ships no coordinates, and the C3 check gates the station feature.

## Decision Drivers
* Every number shown comes from a FerroAstro computation and is pre-registered with provenance before the code that produces it (ADR-0004, ADR-0015). The page shows each term's stated accuracy next to its value.
* The proper-time framework is the IAU 2000 resolutions (B1.3, B1.4, B1.5, B1.9) as written into the IERS Conventions 2010, chapter 10 [5]. This is the framework ACES itself uses [1], [6].
* Clean room: the work is built from papers and the IERS Conventions. No SOFA file is read. ERFA code enters only through the existing `ferroastro-erfa` port (LIC-004). Orekit is not used outside the port lane (ADR-0021).
* Downloaded data follow the existing data policy: pinned by SHA-256 and never committed unless their terms allow it (DEP-017).
* The viewer is a comparison and outreach instrument outside the Mercury ladder. No milestone waits on it.

## Considered Options
1. A new `CLK` program outside the ladder, with its own requirement family: the physics in FerroAstro, the app in relativistic-dynamics (Y-1 to Y-3). **Chosen.**
2. Extend `ferroastro-viewer` (API-004) with an Earth mode. Rejected: that viewer's ABI, metadata and tests are built around the Mercury ladder (ABI version 3). An Earth/ISS mode would add a second, unrelated physics domain to one engine and one ABI.
3. A page that computes its own orbit and clock terms in JavaScript. Rejected: it would bypass FerroAstro's tested physics and its stated accuracies, which are the point of the request.

## Decision Outcome
Chosen: option 1, the **CLK program**.

### 1. Physics: the clock model
**Framework.** Coordinate time is TCG in the GCRS. The ground clock and the ISS clock each keep proper time τ. The model follows the IERS Conventions 2010 §10.1–10.2 [5] and Ashby [7] to order c⁻². Over the averaging times the page shows, the c⁻⁴ terms are below 10⁻¹⁸ and are neglected; the error budget states this. A clock at GCRS position x with velocity v has

dτ/dTCG = 1 − [U_E(x) + U_tidal(x) + v²/2] / c²,

where U_E is the Earth's potential as a positive depth, including J₂ (and J₃, J₄ as listed below), and U_tidal is the Sun and Moon tidal potential. A ground clock at rest on the rotating Earth uses the same expression, with v = ω × x and the Earth's gravity potential at its site. Equivalently, it uses dτ/dTT = 1 + L_G − W(x)/c², where W is the gravity-plus-rotation potential and L_G = 6.969290134 × 10⁻¹⁰ = W₀/c² is defining (IAU 2000 B1.9). L_G was set from W₀ = 62 636 856.0 m²/s²; the IAG 2015 value, W₀ = 62 636 853.4 m²/s², differs by 2.6 m²/s², that is 2.9 × 10⁻¹⁷ in rate (2.5 ps/day), below every term shown, and L_G stays the defining constant. Every term below is a separate output of the engine, so the page can show each one with its accuracy.

**Magnitudes for the ISS.** These are first-order estimates by the maintainer, for a near-circular orbit of radius r ≈ 6 798 km (altitude about 420 km) and v ≈ 7.66 km/s. Step C1 replaces each with a value pre-registered from the cited papers.

| Term | Expression | Fractional rate | Per day |
|---|---|---|---|
| Velocity dilation, ISS | −v²/(2c²) | −3.26 × 10⁻¹⁰ | −28.2 µs |
| Monopole potential, ISS minus geoid | (L_G − GM/(rc²)), with W₀ inside L_G | +4.45 × 10⁻¹¹ | +3.85 µs |
| Net ISS clock against TT (geoid) | sum of the two | −2.82 × 10⁻¹⁰ | −24.3 µs |
| J₂, secular part | orbit mean of (GM/rc²) J₂ (R/r)² P₂(sin φ) at i = 51.6° (⟨P₂⟩ ≈ −0.04), plus the J₂ change of the mean speed | ≈ −2.5 × 10⁻¹⁴ (potential) and ≈ 3 × 10⁻¹³ (speed) | ≈ 2 ns (potential) and ≈ 25 ns (speed) |
| J₂, periodic part | the remaining P₂(sin φ) variation along the orbit | ±3 × 10⁻¹³ at twice the orbital frequency | 0.1 to 0.5 ns amplitude (integrated) |
| Orbit eccentricity (e ≈ 5 × 10⁻⁴) | periodic term 2√(GMa) e sin E / c² | — | ≈ 0.6 ns amplitude per orbit |
| Ground station above the geoid (Wettzell ≈ 0.6 km; Grasse/Calern, the labelled T2L2 site, ≈ 1.3 km) | g h / c² | 7 × 10⁻¹⁴ to 1.4 × 10⁻¹³ | 6 to 12 ns |
| Sun and Moon tidal potential | U_tidal difference across the baseline | ≲ 10⁻¹⁶ | sub-ns |

**The laser link (ELT).** The ground station fires a laser pulse at the ISS and records its emission time on the ground clock. The ISS detector records the arrival time on the ACES clock, and the retroreflector returns the pulse for a two-way range [3], [4]. The time offset is the arrival time minus the emission time minus the one-way light time. The one-way light time is half the two-way range divided by c; the corrections below account for the asymmetry between the up leg and the return, and it is these asymmetry corrections, not the light time itself, that are small:

| Term | Expression | Size for the ISS |
|---|---|---|
| One-way light time | ρ/c ≈ (two-way range)/(2c), with ρ = 420 km (zenith) to about 2 000 km (low elevation) | 1.4 to 7 ms; taken from the measured two-way range, so it is not a model output in the time transfer |
| Motion during the round trip | about (ρ̇/c)(ρ/c) = ρρ̇/c², from the asymmetry between the up leg and the return | about 0.11 to 0.16 µs at ρ = 2 000 km and ρ̇ = 5 to 7 km/s; must be modelled |
| Sagnac (Earth rotation during transit) | ω · (x_g × x_s) / c², with ω the Earth's angular velocity | 0 at zenith, up to about 10 ns at low elevation |
| Shapiro delay in the Earth's field | (2GM/c³) ln[(r_g + r_s + ρ)/(r_g + r_s − ρ)] | about 2 to 9 ps |
| Troposphere (optical, not relativistic) | mapped zenith delay [5, ch. 9] | about 8 ns at zenith. Its asymmetry between the legs cancels to first order; the residual is modelled. |

**Accuracy statement.** Every term carries an accuracy. That accuracy is the larger of two numbers: the model truncation, stated from the cited paper's next order, and the propagation of the input errors (orbit, station, Earth orientation) through the term's partial derivatives. For the rate terms, the sensitivity to an orbit error has a potential part and a velocity part:
* **Potential part:** a radial error δr changes GM/(rc²) by GM δr/(r²c²) ≈ 9.6 × 10⁻¹⁴ per km (8 ns/day per km).
* **Velocity part:**
  - At fixed orbital energy, v² = 2GM/r − GM/a changes by −2GM δr/r², so v²/(2c²) changes by the same GM δr/(r²c²) again. A periodic radial error at fixed energy therefore changes the total rate by 2GM δr/(r²c²) ≈ 1.9 × 10⁻¹³ per km.
  - For a change δa of the semi-major axis on a near-circular orbit, the total rate (3/2)GM/(ac²) changes by (3/2)GM δa/(a²c²) ≈ 1.4 × 10⁻¹³ per km. This error is secular.
* **Direct velocity errors:** an error δv enters directly as v δv/c² ≈ 8.5 × 10⁻¹⁴ per m/s.

The page shows this budget next to each term.

**What exists, and what is missing.**

| Need | Status |
|---|---|
| TT, TCG, TAI, UTC; L_G | Exists: `ferroastro-time`, and `tttcg`/`tcgtt`/`elg` in `ferroastro-erfa` |
| Leap seconds and UT1−UTC | Exists: USNO pins (FA #105) |
| GCRS ↔ ITRS (precession, nutation, Earth rotation angle, polar motion) | Partly: `pmat06` exists. Nutation, the Earth rotation angle, polar motion and the CIO chain are M7 (ADR-0018), not yet ported. M7 comes first (V-6). |
| Geocentric J₂ | Exists as a rung force for a central body. It needs a geocentric LEO configuration with J₃ and J₄ and an Earth pole from Earth orientation. |
| Drag, solar radiation pressure | Missing (V-7). Drag lowers the ISS by tens of metres per day, and by a few hundred near solar maximum. Within a fitted one-day arc its effect is absorbed by the fit (§2). |
| Proper-time accumulation along the orbit | Exists for a monopole potential (PHY-022, the `s` clock). It needs the J₂ potential term and the separate per-term outputs. |
| Link geometry, link terms, stations | Missing. New in the CLK crate. |
| 3D globe page | Missing; built in the app (V-8, Y-3). |

### 2. Orbit (V-2, V-5, V-7, X-1, Y-3)
**Chain.** TLE (fetched from CelesTrak by the app on each run, hash logged) → clean-room SGP4 over a one-day arc → TEME → GCRS through the M7 chain → least-squares fit of FerroAstro's orbit to those positions (X-1) → FerroAstro orbit over the displayed day, with the geocentric force set (the Earth's monopole, J₂–J₄, Sun and Moon from DE440; no drag, V-7).

**Clean-room SGP4.** A new FerroAstro crate (name provisional `ferroastro-sgp4`; SGP4 is astrodynamics, so it stays out of ferro-fidelity, whose ADR-0001 excludes it) is written from the published papers only:
* F. R. Hoots and R. L. Roehrich, *Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets*, 1980 [10];
* D. A. Vallado, P. Crawford, R. Hujsak and T. S. Kelso, "Revisiting Spacetrack Report #3", AIAA 2006-6753 [11], which corrects and completes the 1980 report and defines the TEME frame of the output.

**No SGP4 source code in any language is read.** This covers Appendix F of [11], every port derived from it (including permissively licensed ports such as the Vallado-derived MIT ports), Orekit's SGP4/SDP4, and any other implementation. It holds until an ADR-0021-style licence check (licence grant, provenance and derivation chain) has cleared a named source. The founder has not decided to clear any, so for this ADR none is cleared. The authors of [11] place no licence on their accompanying code and ask only for citation ([11], FAQ). "No licence" is not a permissive licence, and a permissive licence on a port does not clear the code it was derived from. **Readable parts of [11]:** the text, the equations, Appendix D (the test TLEs) and Appendix E (the `TCPPVER.OUT` results). **Excluded:** "Appendix F – Computer Code Listing", the C++ SGP4 listing of about 3 000 lines that the PDF contains (an earlier reading said its table of contents labels it D; the Rev 3 PDF pinned by the C2 reading note has no table-of-contents page, and the listing starts on its page 49). Whoever reads the PDF for this work stops before that appendix; the reading note of C2 records the page range read.

**The pinned publication.** [11] is the PDF as distributed at celestrak.org/publications/AIAA/2006-6753/, pinned by SHA-256 at C2 with its retrieval date and the revision line printed on it. The constants are WGS-72, as used for the paper's verification results, and the operating mode is the one stated in Appendix E for `TCPPVER.OUT`, including its Lyddane choice. These choices are written into `tests/vectors/sgp4.toml`.

**SGP4 verification vectors.** The test TLEs of Appendix D, with their tabulated positions and velocities from Appendix E, are registered in `tests/vectors/sgp4.toml` before any SGP4 code (ADR-0004), as data. The first release needs the near-Earth branch (SDP4, period > 225 min, is not needed for the ISS); the deep-space cases are registered as out of scope until a later step. Tolerances follow the paper's printed precision (superseded: see the amendment of 2026-12-28 on SGP4 tolerances and the C2 reading).

**TEME.** [11] defines TEME through GMST 1982 (GMST82). M7's ERFA port has GMST06 but no `gmst82`. CLK adds `gmst82` to `ferroastro-erfa` by the existing ERFA 2.0.1 route (BSD-3-Clause, LIC-004, no SOFA file), with its own pre-registered `t_erfa_c` values, so TEME is built exactly as [11] defines it. The GMST06-for-GMST82 substitution is not used.

**The fit (X-1).** Each run of the app fits FerroAstro's orbit to SGP4, through `ferroastro-clk` (CLK-008):
* **Arc:** 24 hours starting at the TLE epoch, about 15.5 orbits. This is the same day the page shows, so the displayed orbit is never extrapolated beyond its fitted arc.
* **Sampling:** SGP4 positions every 60 s (1 441 samples), rotated TEME → GCRS with the M7 chain.
* **Weights:** equal weights on the three position components, with each sample's weight set to the inverse square of SGP4's stated position uncertainty (one value for the whole arc, cited at C1). Velocities are not fitted, because SGP4's short-period velocity terms are its least accurate output.
* **Fitted parameters:** the six components of the GCRS state at the TLE epoch. No drag or empirical acceleration is fitted (V-7).
* **Solver:** ferro-fidelity's weighted least squares (ff-lsq, step 7) with the state-transition matrix from the variational equations (ff-ode), through the ADR-0020 adapter, or FerroAstro's own estimator if the adapter is not yet built. The fit reports its residual RMS, its covariance and its condition estimate.

**Error budget of the fitted orbit (derived; C1 pre-registers each figure from the cited sources).**
* **SGP4 against the true orbit (ε_S).** SGP4 is an analytic theory with first-order short-period terms. For the ISS its error is about 1 km at the TLE epoch and grows by a few km per day, to be cited at C1 from published TLE-accuracy studies. So ε_S(t) ≈ 1 km + g·t, with g of a few km/day, mostly along track: about 1 km at the start of the arc and up to about 3 to 4 km at its end. Its short-period truncation shows up as residuals at the orbital period and twice it, at the level of hundreds of metres.
* **What the fit removes.** Over 15.5 orbits the periodic part of SGP4's error averages out of the fitted semi-major axis. What remains in a is the error of SGP4's mean motion against the truth: if SGP4 drifts by ΔL ≈ 3 km along track over the day, the fitted δa ≈ ΔL/(3πN) ≈ 3 km/(3π × 15.5) ≈ 20 m.
* **Drag inside the arc (ε_f).** A decay rate ȧ changes the mean motion by ṅ = −(3/2)(n/a)ȧ, so over time t the decaying orbit runs ahead of a constant-a orbit by Δs(t) = a·½ṅt² = −(3/4)·n·ȧ·t² along track. With n = 1.13 × 10⁻³ rad/s and T = 1 day this gives:

  | Decay ȧ | Solar activity | Along-track Δs(T) |
  |---|---|---|
  | 50 m/day | typical | 3.7 km |
  | 100 m/day | — | 7.3 km |
  | 300 m/day | near solar maximum | 22 km |

  The fit, at constant a, absorbs the best linear part of this quadratic. The least-squares linear fit to t² over [0, T] is T·t − T²/6, so the residual t² − T·t + T²/6 is largest at the arc ends, at Δs(T)/6, and its RMS is Δs(T)/(6√5). That gives a residual at the arc ends of 0.6 km at 50 m/day, 1.2 km at 100 m/day and 3.7 km at 300 m/day. Each run reports its fit residual RMS, and the decay rate is not assumed: the residual measures it.
* **Resulting error.** ε_S and ε_f are independent, so they add in quadrature: ε(t) = √(ε_S(t)² + ε_f(t)²), mostly along track, with radial errors about ten times smaller.
  - At typical activity (50 m/day, g ≈ 3 km/day): about 1.2 km at the start of the arc, 2.5 km mid-arc and 4 km at the end.
  - Near solar maximum (300 m/day): up to about 5.4 km at the end of the arc.

  Each run computes ε(t) from its own fit residual and SGP4's cited growth. A 1 m/s velocity error of the unfitted epoch state (δa ≈ 1.8 km, about 17 km per orbit) does not arise.

**Effect on the outputs.**
* **Link windows:** an along-track error δs shifts the whole pass, and so each edge, by δs/v at v = 7.66 km/s. A radial or cross-track error δh changes the elevation at the mask by about δh/ρ; with ρ ≈ 2 000 km and an elevation rate near the mask of about 3 × 10⁻³ rad/s, a δh of 0.3 km gives about 0.05 s. The two add in quadrature: δt ≈ √((δs/v)² + (δh/(ρĖ))²). For δs up to 3.8 km this is at most 0.5 s, the stated ±0.5 s; that covers the whole day at typical activity except the last hours, where ε ≈ 4 km gives about 0.55 s. Each run computes its own δt(t) from ε(t) and shows it; near solar maximum it reaches about 0.7 s at the arc ends. Station-coordinate errors (centimetres) and M7 rotation errors (milliarcseconds) are negligible here.
* **Clock rate terms:** the secular error comes from δa ≈ 20 m: 1.4 × 10⁻¹³ per km × 0.02 km ≈ 3 × 10⁻¹⁵, or 0.25 ns/day. The periodic errors (a radial error of about 0.3 km at fixed energy, about 6 × 10⁻¹⁴, and a velocity error δv ≈ n·δs ≈ 3.4 m/s at the orbital period, v δv/c² ≈ 2.9 × 10⁻¹³) integrate to amplitudes of about (P/2π) × rate ≈ 885 s × rate, at most about 0.3 ns. Both are pre-registered at C1.
* **Link terms:** each is the partial derivatives of the term times the orbit errors δρ and δρ̇. Here δρ ≈ 3 km and δρ̇ ≈ n·δρ ≈ 3.4 m/s, with n = 2π/5 560 s.
  - **Motion asymmetry ρρ̇/c²:** δ = (ρ̇·δρ + ρ·δρ̇)/c². At ρ = 2 000 km and ρ̇ = 5 to 7 km/s this is 0.24 to 0.31 ns, a fractional 1.5 × 10⁻³ of the 111 to 156 ns term. If ρ is taken from the measured two-way range, the ρ·δρ̇ part remains: about 0.075 ns.
  - **Sagnac ω·(x_g × x_s)/c²:** δ ≤ ω·|x_g|·|δx_s|/c² ≈ 0.016 ns.
  - **Shapiro:** δ = (2GM/c³)·2(r_g + r_s)δρ/[(r_g + r_s)² − ρ²] ≈ 1 × 10⁻¹⁴ s, negligible.
  - **Tropospheric asymmetry:** the term itself is about (ρ̇/c)·τ_trop ≈ 1 ps at 10° elevation; its orbit-error change is far below that.

  Only the asymmetry budget was wrong in the previous draft, which gave less than 1 ps; the Sagnac and Shapiro figures are unchanged. The predicted one-way light time shifts by up to 10 µs, but in the time transfer the light time comes from the measured two-way range, not from this orbit.

**Age (W-2).** Each run uses a TLE no older than 24 hours when the run starts, and shows only its own fitted day. The 24 h limit was first chosen on a drag argument. It now protects against two things: the growth of SGP4's own error with time from the TLE epoch, and the fit arc becoming longer than the period over which a drag-free model can follow the decay. The page shows the TLE epoch, the time of the run and the data age.

**TLE handling in the app (W-1, Y-3).** The app, not FerroAstro, fetches TLEs:
* Each run of each user's copy fetches the ISS TLE from CelesTrak itself, so no TLE is redistributed by the institute.
* It follows CelesTrak's usage policy: it requests the single ISS element set, not a bulk catalogue, at most once per CelesTrak update. A local cache has a time-to-live of two hours, CelesTrak's stated update interval for GP data (to be confirmed against the policy text at C3); within the TTL the cached copy is used.
* The cache lives in the user's cache directory (`$XDG_CACHE_HOME/iss-clock-viewer/` or the platform equivalent), outside the repository. The app's `.gitignore` also excludes any in-tree fallback cache, so a TLE is never committed.
* The app refuses a TLE whose epoch is more than 24 hours before the run starts, with a stated error, and shows the data age on the page.
* The app records the TLE's SHA-256 and retrieval time in its log, and the hash prefix on the page, never the TLE lines.

There is no per-TLE founder sign-off: the founder signed off the source, CelesTrak (W-1), and each user fetches their own copy.

**TLE sources and their terms (W-1: CelesTrak).**
* **CelesTrak** (T. S. Kelso) republishes the US Space Force GP element sets without an account. Its usage policy (updated 2026-11-16) governs download load and asks for compressed, rate-limited requests and no repeated downloads of unchanged data. The search found no explicit redistribution licence. The app therefore never redistributes a TLE: each user fetches their own.
* **Space-Track.org** is not used. Its user agreement restricts redistribution to third parties.

### 3. Ground stations and the link cone (V-4, V-9)
* **Stations (all ELT stations, V-9).** The ELT ground segment's calibrated SLR stations, from the ELT project's workshop papers and calibration reports [3], [4], [12]:

  | Station | Site | ELT role | Coordinates source |
  |---|---|---|---|
  | Wettzell (WLRS, SOS-W) | Bad Kötzting, Germany | ACES primary station; ELT calibration 2014 | ILRS site log [8], ITRF2020 SLR solution [9] |
  | Graz | Lustbühel, Austria | calibrated 2015 and 2016 | ILRS site log, ITRF2020 |
  | Herstmonceux | East Sussex, UK | calibrated 2016 (calibration report [12]) | ILRS site log, ITRF2020 |
  | Potsdam | Telegrafenberg, Germany | calibration planned 2019, listed as calibrated in 2024 | ILRS site log, ITRF2020 |
  | Zimmerwald | Bern, Switzerland | calibrated (planned 2017) | ILRS site log, ITRF2020 |
  | Grasse (MéO) | Calern plateau, Caussols, France | **"T2L2 station, not ELT"** (W-3): the station of the earlier T2L2 optical time transfer on Jason-2; no source names it as an ELT station | ILRS site log of the MéO station (ILRS station 7845, Observatoire de la Côte d'Azur), ITRF2020 SLR solution |

  Grasse is shown with its label wherever it appears: station list, globe and link windows. The list is checked against an official ESA or ILRS participant list at C3 if one is published; the search found none.
* **Coordinate terms.** The ILRS site logs are archived at NASA CDDIS and on the ILRS website. The ILRS asks users to acknowledge its resources and to cite CDDIS/EDC when its data or products are used; no explicit licence text was found, so the site logs are used download-only and cited until a terms check at C3 says otherwise. ITRF2020 station solutions are published by IGN; their terms are also checked at C3. Under Z-3, the station positions derived from them (a few numbers per station, with epoch and velocity) are committed, to FerroAstro's vectors and to the app, only after the C3 terms check finds this allowed. **Until then the app ships no station coordinates, and the station feature (the stations, the cone footprints, the link windows and the link terms) is off. The page shows the orbit and the clock-rate terms only, with a label saying the stations wait on the terms check.** If C3 finds committing not allowed, the station feature stays off, and a new founder question is asked.
* **The cone.** The ELT detector has a wide field of view: a receiver configuration with uniform sensitivity over 120° is reported by Procházka and co-workers in the IEEE Frequency Control Symposium proceedings [13]. Whether that means a ±60° half-angle about nadir is checked against the ELT documents at C2. The cone is drawn from the ISS at the detector's half-angle, along its pointing direction (nadir unless the source states otherwise). A ground station is in the link when four conditions hold together:
  - the ISS is above the station's elevation mask;
  - the station lies inside the detector cone;
  - the station's own tracking limits allow it;
  - the line of sight between them clears the Earth.
  
  The ELT documents give the elevation masks used for ISS tracking [3], [4]; each value is cited at C2. Until then the page shows a labelled assumption, never an unlabelled number. Pass and link windows are computed in FerroAstro with event location (ferro-fidelity roots), and drawn by the app as highlighted arcs.

### 4. Split of work and the app (Y-1 to Y-4)
**FerroAstro supplies the physics.** Everything that computes a number shown in the app lives in FerroAstro (public, Apache-2.0), tested against pre-registered vectors:

| FerroAstro crate | What the app uses | Step |
|---|---|---|
| `ferroastro-sgp4` (new) | the clean-room near-Earth SGP4 with TEME output (CLK-007) | C2 |
| `ferroastro-erfa` | `gmst82` (new) and the M7 Earth-orientation chain (TEME, GCRS, ITRS) | M7, C2 |
| `ferroastro-time` | TT, TCG, TAI, UTC and UT1 from the USNO pins | exists |
| `ferroastro-frames` | typed GCRS, ITRS and TEME frames and rotations | exists, extended at M7 |
| `ferroastro-forces`, `ferroastro-propagate` | the geocentric LEO force set (J₂–J₄, Sun and Moon) and propagation | C4 |
| `ferroastro-ephem` | DE440 Sun and Moon positions | exists |
| `ferroastro-clk` (new) | the fit to the SGP4 arc (X-1, CLK-008; ff-lsq and ff-ode through the ADR-0020 adapter), the per-term clock and link terms and their sums (CLK-001, CLK-002), the station geometry, cone and link windows (CLK-004) | C4, C5 |

ferro-fidelity crates (`-real`, `-lsq`, `-ode`, `-roots`) enter only through FerroAstro, at the commit FerroAstro pins (ADR-0017).

**The app lives in relativistic-dynamics (Y-2).** That repository is the institute's private research repository on proper-time physics, in Python with uv. A read-only check of its default branch on 2026-12-26 found no Rust workspace, no CI workflow and no `AGENTS.md`; its `CLAUDE.md` sets Python 3.14/uv, the open verification stack and the citation rules. The app is added as a self-contained Cargo project in its own directory, so nothing else in the repository changes:

```
relativistic-dynamics/
└── apps/iss-clock-viewer/
    ├── LICENSE           # Apache-2.0 (Z-1); SPDX headers in every file
    ├── Cargo.toml        # one binary; FerroAstro crates pinned by git rev (full SHA)
    ├── Cargo.lock        # committed, for reproducible builds
    ├── rust-toolchain.toml
    ├── deny.toml         # licence policy: permissive only, as in FerroAstro
    ├── README.md         # cargo run, what is fetched, the data policy, the localhost default
    ├── REQUIREMENTS.md   # the app requirements that move with it (CLK-003, CLK-006)
    ├── .gitignore        # target/, any in-tree cache, local logs
    ├── src/
    │   ├── main.rs       # CLI flags (port, bind address, cache dir); starts the server
    │   ├── fetch.rs      # CelesTrak fetch, TTL cache, 24 h refusal, SHA-256 log
    │   ├── compute.rs    # calls ferroastro-sgp4 and ferroastro-clk for one run
    │   ├── server.rs     # serves the page and the result JSON on 127.0.0.1
    │   └── page.rs       # embeds the static page
    ├── web/
    │   ├── index.html
    │   ├── app.js        # globe, track, cone, windows, clock panel, data age
    │   ├── controls.js   # hand-written camera controls
    │   └── vendor/       # three.js module build and Natural Earth, pinned, with licences
    └── tests/            # fetch, cache, age refusal, server bind, page parse
.github/workflows/iss-clock-viewer.yml   # Z-2: fmt, clippy, tests, cargo-deny for apps/iss-clock-viewer, on push and PR; self-hosted Tower runner (private repo)
```

* **Pinning.** `Cargo.toml` names each FerroAstro crate as `{ git = "https://github.com/Proper-Time-Physics-Institute/FerroAstro", rev = "<full SHA>" }`, all at one commit, the way FerroAstro pins ferro-fidelity (ADR-0017). `Cargo.lock` is committed. A FerroAstro bump is its own app commit that names the new SHA.
* **Local server.** The binary binds to `127.0.0.1` only by default. Another address needs an explicit flag, and the README warns against exposing it. It serves the page and one result JSON document per run, and has no write endpoint.
* **Page and three.js.** three.js (MIT) is **vendored** in `web/vendor/three/` at an exact pinned version: the module build (`three.module.js`, `three.core.js`), with its MIT licence text beside it, a NOTICE line, and each file's SHA-256 recorded in the app README and checked by a test. Vendoring is chosen over cdnjs because:
  - a local app should not need a third-party request to render;
  - the page then works offline from a cached TLE;
  - the bytes cannot change under a pinned version.

  The cost is about 1.3 MB in the repository and the MIT notice obligation. cdnjs's 0.188.0 offers only the module builds and no `OrbitControls`, and vendoring changes nothing about that. The page imports the module build with `<script type="module">`, and the camera controls (drag to rotate, wheel to zoom, reset) are hand-written. Natural Earth coastlines (public domain) are vendored the same way.
* **What the page shows:**
  - the globe;
  - the ISS track over the fitted day, and its position at a chosen time;
  - the six stations, with Grasse labelled "T2L2 station, not ELT", once the C3 terms check allows their coordinates (Z-3);
  - the detector cone;
  - highlighted link windows, with each run's computed edge error (about ±0.5 s at typical activity);
  - a clock panel with the per-term curves and the two sums (CLK-002), each with its accuracy band and its provenance (requirement ID and vector ID);
  - the data age, the TLE epoch and the TLE hash prefix. No TLE line is shown.
* **Labels.** Values that are maintainer estimates (this ADR's tables) are never shown as results. The page shows only computed outputs, and labels every assumption, such as an uncited mask.

### 5. Requirements, vectors, plan
Requirements CLK-001 to CLK-008 ([CLK.md](../requirements/CLK.md)), all `draft`:
- **CLK-001:** the clock model and its framework.
- **CLK-002:** per-term outputs with stated accuracy.
- **CLK-003:** the app's TLE fetch, cache, 24 h refusal and age stamp (moves with the app).
- **CLK-004:** stations, cone and link windows.
- **CLK-005:** the Earth-orientation chain, with its stated error.
- **CLK-006:** the app's local server and page: localhost binding, computed results only, labels, provenance, data age and vendored three.js (moves with the app).
- **CLK-007:** the clean-room SGP4 and its published verification cases.
- **CLK-008:** the fit to the SGP4 arc and its error budget.

**Which requirements stay and which move.** CLK-001, CLK-002, CLK-004, CLK-005, CLK-007 and CLK-008 are physics. They stay in FerroAstro and are verified by FerroAstro tests. CLK-003 and CLK-006 describe the app. They are drafted here so the design is complete, and they move with the app: when the app lands in relativistic-dynamics, its `REQUIREMENTS.md` takes them over and its tests cite them, and FerroAstro marks them `retired`, with a pointer to the app.

The vector plan: `tests/vectors/clk.toml` pre-registers the magnitudes above from the papers ([1], [5], [6], [7]), each with the paper's precision and a tolerance justified from it. Before any CLK code, it adds the GPS-style cross-check already derived in PHY-022 (a) and closed-form circular-orbit values.

**Plan (sub-steps; each is one PR, reviewed as usual). M7 comes first (V-6):**
* **C0.** This ADR, CLK.md and the founder's decisions V-1 to V-9, W-1 to W-3, X-1, X-2, Y-1 to Y-4 and Z-1 to Z-3.
* **M7 (prerequisite, ADR-0018).** The Earth-orientation milestone: its entry vector PRs (#88 and #89 in M7's row), then the ERFA port of nutation, the Earth rotation angle, polar motion and the CIO-based GCRS ↔ ITRS chain with EOP ingestion (amended 2026-12-28, below: IERS C04 for validation and goldens, USNO `finals2000A` for the viewer's live and predicted data). CLK work that needs the chain (C3 onward) waits for M7's exit. C1 and C2 can run in parallel with M7 because they add no code that uses it.
* **C1.** The error-model note and `clk.toml`: every term's closed form, magnitude and accuracy from the papers; the GPS and circular-orbit cross-checks; station heights; SGP4's published accuracy; the fit error budget and the window-edge statement.
* **C2.** Clean-room SGP4: [11] pinned by hash with its reading note (text, equations, Appendices D and E; Appendix F excluded); `tests/vectors/sgp4.toml` from Appendices D and E first; `gmst82` added to `ferroastro-erfa` with its `t_erfa_c` values; then the near-Earth SGP4 crate, checked against the vectors.
* **C3.** Terms checks and FerroAstro pins:
  - the CelesTrak usage policy text (fetch interval, TTL);
  - the station coordinate sources (ILRS site logs, ITRF2020) for the five ELT stations and Grasse. This check gates the station feature (Z-3): only if it finds committing allowed are the derived coordinates committed, to `clk.toml` and the app;
  - the cited elevation masks and cone half-angle.

  Each is signed off by the founder. TLEs are never pinned in FerroAstro; its vectors use the Appendix D test TLEs.
* **C4.** In FerroAstro: the geocentric LEO force set (J₂–J₄, Sun and Moon; no drag), and the fit to the SGP4 arc through M7 (X-1, CLK-008) with its error budget, in `ferroastro-clk`.
* **C5.** In FerroAstro: the rest of `ferroastro-clk`:
  - the per-term proper-time accumulator, extending PHY-022's `s` clock with the J₂ potential and per-term outputs;
  - the link geometry and the windows;
  - the light-time, Sagnac and Shapiro terms;
  - native vectors and a digest.
* **C6.** In relativistic-dynamics: the app (Y-1 to Y-3), Apache-2.0 (Z-1), pinned to the FerroAstro commit that completes C5, with its own tests for CLK-003 and CLK-006 and the small CI workflow (Z-2). Its station feature is enabled only if C3 has allowed committing the coordinates (Z-3); otherwise the first release shows the orbit and the clock-rate terms only.
* **C7 (later, own ADR).** A full atmosphere model (NRLMSISE-class) for drag (V-7), with its own data terms.
* **C8.** An optional comparison with published ACES/ELT results, if any are public by then, as a separate study.

## Consequences
* Good, because every number on the page is a tested FerroAstro output with its accuracy, and the physics is the proper-time framework the institute studies.
* Good, because the work reuses the time scales, the USNO pins, the propagator, PHY-022's clock accumulator and the viewer's no-import ABI pattern.
* Bad, because the viewer now waits for M7, a milestone that was scheduled after the ladder (V-6); M7 moves earlier in practice.
* Bad, because without drag the fit leaves a residual over the day that grows near solar maximum; the page states it.
* Bad, because each user's run depends on CelesTrak being reachable, or on a TLE cached within 24 hours, and two runs on the same day can show different TLEs.
* Good, because no TLE is ever redistributed, and the physics stays public and tested in FerroAstro while the app stays in the institute's private repository.
* Neutral: the program is outside the ladder and changes no existing requirement or digest.

## Validation
Each CLK requirement has a test that reads its expected value by ID from `tests/vectors/clk.toml`. The per-term clock outputs are checked against closed forms on circular and eccentric two-body orbits, and against PHY-022's GPS values. The windows are checked against independently computed geometry on synthetic passes. The app in relativistic-dynamics checks its fetch, cache, age refusal, localhost binding and page with its own tests (CLK-003, CLK-006). Every number in the result JSON must come from the FerroAstro computation, every assumption and Grasse must carry their labels, the data age must be present, and no TLE line may appear.

## Founder decisions (2026-12-26, second questionnaire)
The questions W-1 to W-3 were answered on 2026-12-26 and are recorded verbatim. 
* **W-1 TLE source.** "CelesTrak, download-only (Recommended)". Each TLE comes from CelesTrak, is pinned by SHA-256, is never committed, and is credited to CelesTrak and its source. No account is used.
* **W-2 Initial-state age limit.** "24 h (Recommended)". As implemented after X-1 and Y-3: each run of the app uses a TLE no older than 24 hours, shows only its own fitted day, and shows the data age (§2, "Age").
* **W-3 Grasse.** "Add, labelled". Grasse (MéO, Calern) is a sixth station, labelled "T2L2 station, not ELT" wherever it is shown.

## Amendment 2026-12-28: SGP4 tolerances and the C2 reading
*Founder decisions 2026-12-28 (maintainer session questionnaire, answers recorded verbatim).*

1. **Tolerances: "1 mm budget, amend ADR (Recommended)".** The SGP4 verification vectors carry an implementation budget instead of the printed precision: 1×10⁻⁶ km in position and 2×10⁻⁹ km/s in velocity. The printed half-units (5×10⁻⁹ km, 5×10⁻¹⁰ km/s) leave no room for the arithmetic differences between two correct double-precision implementations over runs of up to 4320 min. The derivation is in `docs/validation/sgp4-reading-note.md`. §2 "SGP4 verification vectors" and CLK-007 are amended to match.
2. **The C2 reading incident: "Accept, record, fresh coder (Recommended)".** While locating the appendices, a per-page script extracted the text of every page of [11] in memory, Appendix F included, and displayed only punctuation counts and "Appendix" heading lines. No code text was displayed or used. The vectors, transcribed from pages 34–48 only, are kept, and the reading note records the incident. The near-Earth SGP4 code (C2, next part) is written by an author that has never opened the PDF; it works from the equations of [11] as transcribed for it from the pages before the appendices, and from the registered vectors.

## Amendment 2026-12-28: Earth-orientation sources by role
*Founder decision 2026-12-28 (maintainer session questionnaire, answer recorded verbatim: "Both, by role").* The M7 bullet of §5 said EOP ingestion is "from the pinned USNO files", while ADR-0018 §3 and PHY-027 name the IERS EOP C04 series. The founder settled the conflict by giving each source its own role:

1. **Validation and goldens: IERS EOP C04.** The product is `iers-eop-20-c04` (ADR-0018 §3, pinned 2026-12-19). The M7 Earth-orientation chain's data-tier tests (PHY-027) will read the C04 snapshot once its EOP code exists (provisional until the M7 EOP PR). PHY-027 is unchanged. The M7 goldens themselves use synthetic EOP inputs (xp, yp, UT1 − UTC, dX, dY) chosen by the generator (ADR-0018 §2), not IERS data, so this item does not change them. *Maintainer's reading, not part of the founder's answer:* the decision is scoped to the M7 chain; the Orekit parity corpus (`ci/corpus/orekit14/orekit14-smoke.csv`, O0's exit evidence) and `ferroastro-time`'s UT1 keep reading the USNO pins as parity inputs, matching what the Orekit oracle reads. The founder may overrule this reading.
2. **The viewer's live and predicted data: USNO `finals2000A`.** The IERS Rapid Service/Prediction Centre's `finals2000A` series (IAU 2000A, with its predictions; pinned as `usno-finals2000a-all`, FA #105, a dated snapshot; see item 4) supplies the Earth orientation the viewer uses for the current day and the days ahead. A `finals2000A` parser is therefore in scope for the viewer. This answers OI-83 ("also `finals2000A`"; ADR-0018, amended the same day).
3. **What else stays.** The "Leap seconds and UT1−UTC" row of the table in §1 still names the USNO pins (FA #105). Under this amendment, the UT1−UTC values the M7 chain's data-tier validation uses will come from C04 and the USNO EOP values are the viewer's; the Orekit parity inputs keep the USNO pins (item 1, maintainer's reading).
4. **Open (TODO, at C3 or the M7 EOP PR, whichever comes first).** CLK-005 says "with the pinned EOP" and names no product. No requirement yet states the viewer's live EOP source. Nor does one say how the app gets a current `finals2000A`: fetched on each run like the TLE (Y-3), or the dated pin, which is refused once USNO rewrites the file. Its age limit and the error of predicted values in the stated error (CLK-005, CLK-008) are also unstated. No ID is reserved here; that step drafts the requirement, as a new CLK row or an extension of CLK-005.

## Amendment 2026-12-30: SGP4 equation source, phased scope and small choices
*Founder decisions of 2026-12-29 and 2026-12-30 (maintainer session questionnaires, answers recorded verbatim).*

The pages of [11] before its appendices do not print the SGP4 equations; they defer to Hoots, Schumacher and Glover (2004) (*J. Guid. Control Dyn.* 27(2):174–185, [doi:10.2514/1.9161](https://doi.org/10.2514/1.9161)) for them. The transcribed specification for the near-Earth crate therefore needed a further source.

1. **Equation source: "Spacetrack Report #3, maths only (Recommended)" (2026-12-29).** The near-Earth equations come from [10], Section 6 (printed pp. 10–15), with the units, constants and symbols of its pp. 3 and 76–78: the mathematics and prose only, never its FORTRAN listing (printed pp. 16–20, not extracted). Pin: `https://celestrak.org/NORAD/documentation/spacetrk.pdf`, retrieved 2026-12-29 (HTTP 200, no redirect), 484 938 bytes, SHA-256 `0ac48df7724b857c14431764a7baa0bf9aa64e570e3941b7244a15cdaea708bd`, 91 PDF pages, marked "APPROVED FOR PUBLIC RELEASE; DISTRIBUTION UNLIMITED". The PDF is not committed (DEP-017). The pages read are summarised in `docs/validation/sgp4-reading-note.md` §8. The crate's coder worked only from the transcribed specification and the registered vectors, and opened neither publication.
2. **Phased scope: "Phase it: 4 cases first" (2026-12-30).** Three items are settled by neither [10] nor the pages of [11] read: the low-eccentricity drag guard (which terms, what threshold), the error and decay thresholds with their error codes, and what option 'a' changes. The first `ferroastro-sgp4` step therefore covers catalogue numbers 5, 6251, 29238 and 88888, which match every Appendix E row within the registered tolerances. Deferred, with their vectors registered and unchanged:

   | Catalogue | Open item it depends on | What the crate returns today (over the Appendix E rows) |
   |---|---|---|
   | 22312 | perigee below 98 km; the "modified eccentricity too low" error trap and the decay threshold (the paper's p. 14 says about 2840 min, Appendix E stops at 474.2 min) | states within tolerance for the first 22 rows; `FA-E1804` at the last printed row (474.2028672 min), where the mean eccentricity has become negative |
   | 28057 | very low eccentricity (8.84×10⁻⁵): the low-eccentricity drag guard | `Ok` states for all 25 rows, **outside tolerance** (largest differences 1.45×10⁻⁵ km, 7.9×10⁻⁹ km/s) |
   | 28350 | perigee 98–156 km; the "modified eccentricity too low" error-trap threshold | states within tolerance for the first 9 rows (to 960 min); `FA-E1804` for the last 4 (1080–1440 min), negative mean eccentricity |
   | 28872 | sub-orbital error-handling case: error thresholds and codes | `FA-E1804` at initialisation (η ≥ 1) |
   | 29141 | last stages of decay: decay threshold and error codes | `Ok` states for all 22 rows, **outside tolerance** (30.67 km and 0.037 km/s at 420 min); an `Ok` state with \|r\| below the Earth's equatorial radius at its requested stop (440 min) |

   Where the equations themselves become undefined (for example the mean eccentricity leaving [0, 1)), the crate returns `FA-E1804` ("unsettled") instead of guessing the Appendix E rule. It does not detect the regimes of the open items before that, so the deferred cases are **not refused**: the last column, added on review of the merged crate (2026-12-30), records what each returns, and the CLK-007 test pins it. The crate documentation carries a matching warning on `Sgp4::propagate`. Deep-space element sets return `FA-E1803`. Closing the deferred cases needs a further authorised source (Hoots et al. 2004 is the one [11] defers to) or founder-approved rules checked against the vectors.
3. **Small choices: "AIAA values, documented (Recommended)" (2026-12-30).** WGS-72 constants of [11] Table 2 at full precision, with `XKE` = 0.07436691613317 as printed there (not the STR#3 value 0.0743669161); `s` and `(q₀ − s)⁴` formed in double precision from the 78 km and 120 km heights that the STR#3 values encode; Kepler tolerance 10⁻¹² with a cap of 10 iterations and every Newton step bounded by 0.95 rad; two-digit epoch-year pivot 57 (57–99 → 1957–1999, 00–56 → 2000–2056); a guard on 1 + cos i in the long-period term near 180° inclination (now √ε/2 = 2⁻²⁷ ≈ 7.45×10⁻⁹, see below). Each is recorded in the crate's documentation. **Provenance of three values:** the guard's first value, 1.5×10⁻¹², had no basis in the sources read ([11] p. 15 gives no value); it was chosen from the coder's prior general knowledge and equals the value commonly cited for the widely used reference SGP4 code. On founder decision 2026-12-30, "Replace with a derived value (Recommended)", it was replaced before the pull request opened by a value derived from a stated criterion: the denominator 1 + cos i of S-35b, the only equation that divides by it, keeps a relative rounding error of at most √ε (ε = 2⁻⁵², the `f64` machine epsilon). Near cos i = −1 the computed 1 + cos i is exact apart from the ε/2 error of cos i, so the criterion (ε/2)/(1 + cos i) ≤ √ε gives the guard √ε/2 = 2⁻²⁷ ≈ 7.45×10⁻⁹; it binds for inclinations within about 0.007° of 180°. The step bound 0.95 and the pivot 57 equal the reference code's values. The step bound has a basis in the sources (the middle of the "0.9 – 1.0" of [11] p. 17); the pivot 57 has a rationale (1957, the first year of artificial satellites), not a source. None of the three affects a registered in-scope vector. See `docs/validation/sgp4-reading-note.md` §9.1.
   A mutation spot-check found four changes that no in-scope vector detects: the `134/81` term of S-3, the `221` of D4, the `15C₁⁴` term of S-32, and a Kepler tolerance loosened to 10⁻⁶. Review of the merged crate added a fifth: a 2.5 % change in D₃ (S-20). Of the in-scope cases only 6251 exercises D₃ (29238 and 88888 use the simplified-drag form, and case 5's D₃ is too small to move a printed digit); its whole D₃ contribution is about 4.3×10⁻⁶ km, so the 1×10⁻⁶ km budget detects relative errors in D₃ only above roughly 23 %. A unit test pins both sides (D₃ scaled by 0, 0.6 and 1.4 is detected; by 0.975 and 1.025 it is not). These high-order terms rest on the transcription alone until a deferred case or another reference exercises them.
4. **CLK-007 acceptance** is amended to the phased scope, with a pointer to the deferred items above.

## Sources
1. L. Cacciapuoti et al., "Atomic Clock Ensemble in Space", arXiv:2411.02912 (2024); and L. Cacciapuoti, C. Salomon, "Space clocks and fundamental tests: the ACES experiment", Eur. Phys. J. Spec. Top. 172, 57–68 (2009).
2. ESA, "ACES — Atomic Clock Ensemble in Space", mission page (esa.int), and "ACES finds its home in orbit" (April 2025).
3. U. Schreiber et al., "The European Laser Timing (ELT) experiment on board ACES", ILRS 18th Laser Ranging Workshop (2013), and TUM ELT technical notes TUM-TN-003 (Technical University of Munich, asg.ed.tum.de).
4. "The European Laser Timing Experiment and Data Center", ILRS 17th Laser Ranging Workshop, session 13; and the ELT detector papers of I. Procházka and co-workers (ILRS workshops 2011–2017). Exact titles are an entry check at C1.
5. G. Petit, B. Luzum (eds.), IERS Conventions (2010), IERS Technical Note 36, ch. 9 (tropospheric model) and ch. 10 (general relativistic models for space-time coordinates and equations of motion).
6. E. Savalle et al., arXiv:1907.12320 (2019), on the ACES gravitational-redshift test; and the ACES time-transfer modelling papers of the SYRTE group (P. Wolf, P. Delva and co-workers). Exact references are an entry check at C1.
7. N. Ashby, "Relativity in the Global Positioning System", Living Rev. Relativ. 6, 1 (2003).
8. ILRS, station site logs (ilrs.gsfc.nasa.gov), including the MéO/Grasse site log (station 7845).
9. Z. Altamimi et al., ITRF2020 (IGN, itrf.ign.fr), SLR station solutions.
10. F. R. Hoots, R. L. Roehrich, "Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets", 1980 (distributed by CelesTrak, [celestrak.org/NORAD/documentation/spacetrk.pdf](https://celestrak.org/NORAD/documentation/spacetrk.pdf); pinned in the amendment of 2026-12-30).
11. D. A. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, "Revisiting Spacetrack Report #3", AIAA 2006-6753, AIAA/AAS Astrodynamics Specialist Conference, Keystone CO, 2006 (celestrak.org/publications/AIAA/2006-6753/, with FAQ).
12. TUM, "Calibration Report Herstmonceux 2016" (ELT calibration device, campaign 23–27 May 2016), asg.ed.tum.de; and the ELT calibration summaries naming Wettzell, Graz, Herstmonceux, Potsdam and Zimmerwald (ILRS 2017 technical workshop poster by J. Eckl et al.; ILRS 21st workshop, Schreiber).
13. I. Procházka et al., the ELT detector paper in the proceedings of the 2009 IEEE International Frequency Control Symposium (wide field-of-view receiver, 120°); the exact title is an entry check at C2.

Sources 1, 3, 5 and 7 were located on 2026-12-25, and 10–13 on 2026-12-26; the bibliographic details of 4 and 6 are entry checks at C1. No source code was read for this ADR. Magnitudes in the tables are the maintainer's first-order estimates, labelled as such; step C1 replaces each with a pre-registered value from the sources.
