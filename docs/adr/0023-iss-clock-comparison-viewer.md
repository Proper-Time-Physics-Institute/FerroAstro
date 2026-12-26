---
status: proposed
date: 2026-12-25
decision-makers: founder (request and V-1 to V-4, 2026-12-25; V-5 to V-9, W-1 to W-3, X-1 and X-2, 2026-12-26; questionnaire answers to the maintainer session)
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
* **V-1 Platform.** "Web 3D page (Recommended)": an interactive browser page published as a private artifact. Its physics comes from FerroAstro and ferro-fidelity, either as exported data or compiled to wasm.
* **V-2 Orbit.** "FerroAstro propagator": the ISS orbit is propagated by FerroAstro's force models from an initial state. The source of that state is open (V-5).
* **V-3 Clock model.** "Full relativistic (Recommended)". The model includes gravitational redshift with J₂, velocity dilation, the Sagnac and light-time terms of the laser link, and Earth rotation. Each term is shown separately with a stated accuracy.
* **V-4 Ground and cone.** "ACES-style stations (Recommended)": real ACES/ELT laser-ranging stations (the option text said "for example Wettzell and Grasse"; Grasse was later found to be a T2L2 site, not ELT, and is shown labelled, W-3) from public coordinates. The cone shows the terminal's field of view and elevation mask, with passes and link windows highlighted.

## Founder decisions (2026-12-26, questionnaire)
The founder answered V-5 to V-9 on 2026-12-26. The answers are recorded here verbatim; most are not the option this ADR first recommended, and the design below follows them.
* **V-5 ISS initial state.** "TLE at epoch". The initial state comes from a two-line element set (TLE), evaluated by a clean-room SGP4 at its epoch and converted to an osculating GCRS state for FerroAstro's propagator (§2).
* **V-6 Earth orientation.** "Port M7 first". The viewer depends on milestone M7 (ADR-0018): the ERFA Earth-orientation port (nutation, the Earth rotation angle, polar motion, the CIO-based GCRS ↔ ITRS chain) with the pinned EOP. There is no interim chain; M7 comes first in the plan (§5).
* **V-7 Drag.** "Full model later". The first release has no drag. A full atmosphere model (NRLMSISE-class) is a later step with its own ADR. The page shows the data age and the error budget (§2); with X-1 and X-2 the orbit is fitted each day rather than re-initialised.
* **V-8/V-9 Globe and scope.** "three.js; all ELT stations". The globe is three.js (MIT), loaded from cdnjs at a pinned version, and the first release shows every ELT ground station (§3, §4).

## Founder decisions (2026-12-26, third questionnaire)
A refuting check of this ADR showed that a TLE state taken at its epoch carries a velocity error of about 1 m/s, which alone gives δa ≈ 1.8 km and about 260 km/day of along-track error, far more than drag. The founder answered two follow-up questions on 2026-12-26, recorded verbatim:
* **X-1 Initial state.** "Fit to an SGP4 arc (Recommended)". FerroAstro's orbit is fitted by least squares to SGP4 positions over about one day, instead of starting from the SGP4 state at the TLE epoch (§2).
* **X-2 Refresh.** "Republish results daily (Recommended)". A daily job on the host fetches the TLE, runs the whole computation and republishes the private page with derived results only (§2, §4).

## Decision Drivers
* Every number shown comes from a FerroAstro computation and is pre-registered with provenance before the code that produces it (ADR-0004, ADR-0015). The page shows each term's stated accuracy next to its value.
* The proper-time framework is the IAU 2000 resolutions (B1.3, B1.4, B1.5, B1.9) as written into the IERS Conventions 2010, chapter 10 [5]. This is the framework ACES itself uses [1], [6].
* Clean room: the work is built from papers and the IERS Conventions. No SOFA file is read. ERFA code enters only through the existing `ferroastro-erfa` port (LIC-004). Orekit is not used outside the port lane (ADR-0021).
* Downloaded data follow the existing data policy: pinned by SHA-256 and never committed unless their terms allow it (DEP-017).
* The viewer is a comparison and outreach instrument outside the Mercury ladder. No milestone waits on it.

## Considered Options
1. A new `CLK` program outside the ladder, with its own requirement family and a separate engine crate, run daily on the host (X-2). **Chosen.**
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
| Motion during the round trip | about (ρ̇/c)(ρ/c), from the asymmetry between the up leg and the return | up to about 0.1 µs; must be modelled |
| Sagnac (Earth rotation during transit) | ω · (x_g × x_s) / c², with ω the Earth's angular velocity | 0 at zenith, up to about 10 ns at low elevation |
| Shapiro delay in the Earth's field | (2GM/c³) ln[(r_g + r_s + ρ)/(r_g + r_s − ρ)] | about 2 to 9 ps |
| Troposphere (optical, not relativistic) | mapped zenith delay [5, ch. 9] | about 8 ns at zenith. Its asymmetry between the legs cancels to first order; the residual is modelled. |

**Accuracy statement.** Every term carries an accuracy. That accuracy is the larger of two numbers: the model truncation, stated from the cited paper's next order, and the propagation of the input errors (orbit, station, Earth orientation) through the term's partial derivatives. A position error δr of 1 km changes GM/(rc²) by about 1 × 10⁻¹³ (8 ns/day). The page shows this budget next to each term.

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
| 3D globe page | Missing (V-8, X-2). |

### 2. Orbit (V-2, V-5, V-7, X-1, X-2)
**Chain.** TLE (CelesTrak, download-only, pinned by hash) → clean-room SGP4 over a one-day arc → TEME → GCRS through the M7 chain → least-squares fit of FerroAstro's orbit to those positions (X-1) → FerroAstro orbit over the displayed day, with the geocentric force set (the Earth's monopole, J₂–J₄, Sun and Moon from DE440; no drag, V-7).

**Clean-room SGP4.** A new FerroAstro crate (name provisional `ferroastro-sgp4`; SGP4 is astrodynamics, so it stays out of ferro-fidelity, whose ADR-0001 excludes it) is written from the published papers only:
* F. R. Hoots and R. L. Roehrich, *Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets*, 1980 [10];
* D. A. Vallado, P. Crawford, R. Hujsak and T. S. Kelso, "Revisiting Spacetrack Report #3", AIAA 2006-6753 [11], which corrects and completes the 1980 report and defines the TEME frame of the output.

No SGP4 source code is read. The authors of [11] place no licence on their accompanying code and ask only for citation ([11], FAQ); "no licence" is not a permissive licence, so under the founder's rule the code is not read. **Readable parts of [11]:** the text, the equations, Appendix D (the test TLEs) and Appendix E (the `TCPPVER.OUT` results). **Excluded:** "Appendix F – Computer Code Listing", the C++ SGP4 listing of about 3 000 lines that the PDF contains (its table of contents labels it D). Whoever reads the PDF for this work stops before that appendix; the reading note of C2 records the page range read.

**The pinned publication.** [11] is the PDF as distributed at celestrak.org/publications/AIAA/2006-6753/, pinned by SHA-256 at C2 with its retrieval date and the revision line printed on it. The constants are WGS-72, as used for the paper's verification results, and the operating mode is the one stated in Appendix E for `TCPPVER.OUT`, including its Lyddane choice. These choices are written into `tests/vectors/sgp4.toml`.

**SGP4 verification vectors.** The test TLEs of Appendix D, with their tabulated positions and velocities from Appendix E, are registered in `tests/vectors/sgp4.toml` before any SGP4 code (ADR-0004), as data. The first release needs the near-Earth branch (SDP4, period > 225 min, is not needed for the ISS); the deep-space cases are registered as out of scope until a later step. Tolerances follow the paper's printed precision.

**TEME.** [11] defines TEME through GMST 1982 (GMST82). M7's ERFA port has GMST06 but no `gmst82`. CLK adds `gmst82` to `ferroastro-erfa` by the existing ERFA 2.0.1 route (BSD-3-Clause, LIC-004, no SOFA file), with its own pre-registered `t_erfa_c` values, so TEME is built exactly as [11] defines it. The GMST06-for-GMST82 substitution is not used.

**The fit (X-1).** Each daily run fits FerroAstro's orbit to SGP4:
* **Arc:** 24 hours starting at the TLE epoch, about 15.5 orbits. This is the same day the page shows, so the displayed orbit is never extrapolated beyond its fitted arc.
* **Sampling:** SGP4 positions every 60 s (1 441 samples), rotated TEME → GCRS with the M7 chain.
* **Weights:** equal weights on the three position components, with each sample's weight set to the inverse square of SGP4's stated position uncertainty (one value for the whole arc, cited at C1). Velocities are not fitted, because SGP4's short-period velocity terms are its least accurate output.
* **Fitted parameters:** the six components of the GCRS state at the TLE epoch. No drag or empirical acceleration is fitted (V-7).
* **Solver:** ferro-fidelity's weighted least squares (ff-lsq, step 7) with the state-transition matrix from the variational equations (ff-ode), through the ADR-0020 adapter, or FerroAstro's own estimator if the adapter is not yet built. The fit reports its residual RMS, its covariance and its condition estimate.

**Error budget of the fitted orbit (derived; C1 pre-registers each figure from the cited sources).**
* **SGP4 against the true orbit.** SGP4 is an analytic theory with first-order short-period terms; its error for the ISS is about 1 km at the TLE epoch and grows by a few km per day (to be cited at C1 from published TLE-accuracy studies). Its short-period truncation shows up as residuals at the orbital period and twice it, at the hundreds-of-metres level.
* **What the fit removes.** Over 15.5 orbits the periodic part of SGP4's error averages out of the fitted semi-major axis. What remains in a is the error of SGP4's mean motion against the truth: if SGP4 drifts by ΔL ≈ 3 km along track over the day, the fitted δa ≈ ΔL/(3πN) ≈ 3 km/(3π × 15.5) ≈ 20 m.
* **Drag inside the arc.** The drag-free model cannot follow the decay within the day; at typical solar activity the along-track signature is about 7 km over the day (larger near solar maximum). The fit absorbs its mean into a, leaving a residual that grows towards the ends of the arc. The fit residual RMS is reported and enters the budget.
* **Resulting error.** Inside the displayed day, the position error is about the larger of SGP4's own error (1 to 3 km) and the fit residual, mostly along track; radial errors are about ten times smaller. A 1 m/s velocity error of the unfitted epoch state (δa ≈ 1.8 km, about 17 km per orbit) does not arise.

**Effect on the outputs.**
* **Link windows:** an along-track error of δs ≈ 3 km shifts a window edge by δs/v ≈ 0.4 s; window edges are stated as ±0.5 s.
* **Clock rate terms:** a radial error of a few hundred metres changes GM/(rc²) by a few × 10⁻¹⁴, under 3 ns/day.
* **Link terms:** the Sagnac term changes by about 0.02 ns and the asymmetry term by less than 1 ps. The predicted one-way light time shifts by up to 10 µs, but in the time transfer the light time comes from the measured two-way range, not from this orbit.

**Age (W-2, X-2).** Each daily run uses a TLE no older than 24 hours at its start and shows only its own fitted day. The 24 h limit was first chosen on a drag argument. It now protects against two things: the growth of SGP4's own error with time from the TLE epoch, and the fit arc becoming longer than the period over which a drag-free model can follow the decay. The page shows the TLE epoch, the time of the run and the data age.

**Daily job (X-2).** A job on the host runs once a day:
1. fetches the latest ISS TLE from CelesTrak, within its usage policy, records its SHA-256 and retrieval time in the host's dated provenance log, and keeps the file on the host only;
2. runs SGP4, the fit, the propagation, the link windows and the clock terms;
3. writes a page with derived results only (track, windows, terms and budgets) and the TLE's epoch and SHA-256 prefix, but never the TLE lines (results yes, data no);
4. republishes the private page.

**Sign-off.** The founder signed off the source, CelesTrak (W-1). Daily TLE pins are automatic: each is verified by its hash against the provenance log, is never committed, and needs no per-TLE sign-off.

**TLE sources and their terms (W-1: CelesTrak, download-only).**
* **CelesTrak** (T. S. Kelso) republishes the US Space Force GP element sets without an account. Its usage policy (updated 2026-11-16) governs download load and asks for compressed and rate-limited requests; the search found no explicit redistribution licence. TLEs are therefore download-only, never committed and credited to CelesTrak and its source; the page carries only results derived from them.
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
* **Coordinate terms.** The ILRS site logs are archived at NASA CDDIS and on the ILRS website. The ILRS asks users to acknowledge its resources and to cite CDDIS/EDC when its data or products are used; no explicit licence text was found, so the site logs are used download-only and cited until a terms check at C3 says otherwise. ITRF2020 station solutions are published by IGN; their terms are also checked at C3. Station positions derived from them (a few numbers per station, with epoch and velocity) are committed only if those terms allow it.
* **The cone.** The ELT detector has a wide field of view: a receiver configuration with uniform sensitivity over 120° is reported by Procházka and co-workers in the IEEE Frequency Control Symposium proceedings [13]. Whether that means a ±60° half-angle about nadir is checked against the ELT documents at C2. The cone is drawn from the ISS at the detector's half-angle, along its pointing direction (nadir unless the source states otherwise). A ground station is in the link when four conditions hold together:
  - the ISS is above the station's elevation mask;
  - the station lies inside the detector cone;
  - the station's own tracking limits allow it;
  - the line of sight between them clears the Earth.
  
  The ELT documents give the elevation masks used for ISS tracking [3], [4]; each value is cited at C2. Until then the page shows a labelled assumption, never an unlabelled number. Pass and link windows are computed by the engine with event location (ferro-fidelity roots) and drawn as highlighted arcs.

### 4. Viewer architecture (V-1, V-8, X-2)
* **Engine.** A new crate, `ferroastro-clockviewer` (name provisional), runs natively on the host in the daily job (X-2). It composes the existing crates and writes no new force model outside the CLK scope. It produces the pre-registered vectors and a digest of a fixed scenario. Because the page carries only precomputed daily results, the first release needs no wasm module in the page; a wasm build following the `ferroastro-viewer` ABI pattern (API-004) is a later option for interactive what-if runs.
* **Data products, embedded in the page as one JSON document:**
  - the ISS track over the fitted day, in GCRS and ITRS;
  - the six station positions, with Grasse's label;
  - pass and link windows, with their ±0.5 s edge statement;
  - the cone geometry at each sample;
  - the per-term clock series and their sums (CLK-002), each with its accuracy;
  - the TLE epoch, the run time, the data age and the TLE's SHA-256 prefix (no TLE lines).
* **Page.** A single HTML file, republished daily as a private artifact (V-1, X-2). The globe is **three.js** (MIT, V-8) at an exact pinned version from cdnjs. cdnjs's 0.188.0 offers only the module builds (`three.module.js`, `three.core.js`), with no classic minified build and no `OrbitControls`, so the page imports the module build with `<script type="module">`, and the camera controls (drag to rotate, wheel to zoom, reset) are hand-written in the page, about a hundred lines, with no add-on. Coastlines come from Natural Earth (public domain). The page shows:
  - the globe;
  - the ISS track and its position at a chosen time;
  - the stations, with their masks;
  - the detector cone;
  - highlighted link windows;
  - a clock panel with the per-term curves and their sums over the day, each with its accuracy band and its provenance (requirement ID and vector ID) in a tooltip;
  - the data age, prominently.
* **Labels.** Values that are maintainer estimates (this ADR's tables) are never shown as results. The page shows only engine outputs. Assumptions, such as an uncited mask, are labelled.

### 5. Requirements, vectors, plan
Requirements CLK-001 to CLK-007 ([CLK.md](../requirements/CLK.md)), all `draft`:
- **CLK-001:** the clock model and its framework.
- **CLK-002:** per-term outputs with stated accuracy.
- **CLK-003:** the daily job: TLE pin, SGP4 arc, fit, error budget and the page's age stamp.
- **CLK-004:** stations, cone and link windows.
- **CLK-005:** the Earth-orientation chain, with its stated error.
- **CLK-006:** the page: derived results only, labels, provenance and data age.
- **CLK-007:** the clean-room SGP4 and its published verification cases.

The vector plan: `tests/vectors/clk.toml` pre-registers the magnitudes above from the papers ([1], [5], [6], [7]), each with the paper's precision and a tolerance justified from it. Before any CLK code, it adds the GPS-style cross-check already derived in PHY-022 (a) and closed-form circular-orbit values.

**Plan (sub-steps; each is one PR, reviewed as usual). M7 comes first (V-6):**
* **C0.** This ADR, CLK.md and the founder's decisions V-1 to V-9, W-1 to W-3, X-1 and X-2.
* **M7 (prerequisite, ADR-0018).** The Earth-orientation milestone: its entry vector PRs (#88 and #89 in M7's row), then the ERFA port of nutation, the Earth rotation angle, polar motion and the CIO-based GCRS ↔ ITRS chain with EOP ingestion from the pinned USNO files. CLK work that needs the chain (C3 onward) waits for M7's exit. C1 and C2 can run in parallel with M7 because they add no code that uses it.
* **C1.** The error-model note and `clk.toml`: every term's closed form, magnitude and accuracy from the papers; the GPS and circular-orbit cross-checks; station heights; SGP4's published accuracy; the fit error budget and the window-edge statement.
* **C2.** Clean-room SGP4: [11] pinned by hash with its reading note (text, equations, Appendices D and E; Appendix F excluded); `tests/vectors/sgp4.toml` from Appendices D and E first; `gmst82` added to `ferroastro-erfa` with its `t_erfa_c` values; then the near-Earth SGP4 crate, checked against the vectors.
* **C3.** Data pins after the terms checks: the coordinates of the five ELT stations and Grasse (ILRS site logs, ITRF2020) and the cited elevation masks and cone half-angle, each signed off by the founder. TLEs are not signed off per file (X-2).
* **C4.** The geocentric LEO force set (J₂–J₄, Sun and Moon; no drag) and the fit to the SGP4 arc through M7 (X-1), with its error budget.
* **C5.** The CLK engine: the per-term proper-time accumulator (extending PHY-022's `s` clock with the J₂ potential and per-term outputs), the link geometry, the windows, the light-time, Sagnac and Shapiro terms; native vectors and a digest.
* **C6.** The daily job and the three.js page with all six stations (Grasse labelled), republished privately (X-2).
* **C7 (later, own ADR).** A full atmosphere model (NRLMSISE-class) for drag (V-7), with its own data terms.
* **C8.** An optional comparison with published ACES/ELT results, if any are public by then, as a separate study.

## Consequences
* Good, because every number on the page is a tested FerroAstro output with its accuracy, and the physics is the proper-time framework the institute studies.
* Good, because the work reuses the time scales, the USNO pins, the propagator, PHY-022's clock accumulator and the viewer's no-import ABI pattern.
* Bad, because the viewer now waits for M7, a milestone that was scheduled after the ladder (V-6); M7 moves earlier in practice.
* Bad, because without drag the fit leaves a residual over the day that grows near solar maximum; the page states it.
* Bad, because TLEs stay download-only, so the page's orbit cannot be reproduced from the repository alone. The daily provenance log records each TLE's hash.
* Bad, because a daily job and a daily republish add an operational dependency on the host.
* Neutral: the program is outside the ladder and changes no existing requirement or digest.

## Validation
Each CLK requirement has a test that reads its expected value by ID from `tests/vectors/clk.toml`. The per-term clock outputs are checked against closed forms on circular and eccentric two-body orbits, and against PHY-022's GPS values. The windows are checked against independently computed geometry on synthetic passes. The generated page is checked by a test that parses it: every number in its JSON comes from the engine output, every assumption and Grasse carry their labels, the data age is present, and no TLE line appears.

## Founder decisions (2026-12-26, second questionnaire)
The questions W-1 to W-3 were answered on 2026-12-26 and are recorded verbatim. 
* **W-1 TLE source.** "CelesTrak, download-only (Recommended)". Each TLE comes from CelesTrak, is pinned by SHA-256, is never committed, and is credited to CelesTrak and its source. No account is used.
* **W-2 Initial-state age limit.** "24 h (Recommended)". As implemented after X-1 and X-2: each daily run uses a TLE no older than 24 hours and shows only its own fitted day; the page shows the data age (§2, "Age").
* **W-3 Grasse.** "Add, labelled". Grasse (MéO, Calern) is a sixth station, labelled "T2L2 station, not ELT" wherever it is shown.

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
10. F. R. Hoots, R. L. Roehrich, "Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets", 1980 (distributed by CelesTrak).
11. D. A. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, "Revisiting Spacetrack Report #3", AIAA 2006-6753, AIAA/AAS Astrodynamics Specialist Conference, Keystone CO, 2006 (celestrak.org/publications/AIAA/2006-6753/, with FAQ).
12. TUM, "Calibration Report Herstmonceux 2016" (ELT calibration device, campaign 23–27 May 2016), asg.ed.tum.de; and the ELT calibration summaries naming Wettzell, Graz, Herstmonceux, Potsdam and Zimmerwald (ILRS 2017 technical workshop poster by J. Eckl et al.; ILRS 21st workshop, Schreiber).
13. I. Procházka et al., the ELT detector paper in the proceedings of the 2009 IEEE International Frequency Control Symposium (wide field-of-view receiver, 120°); the exact title is an entry check at C2.

Sources 1, 3, 5 and 7 were located on 2026-12-25, and 10–13 on 2026-12-26; the bibliographic details of 4 and 6 are entry checks at C1. No source code was read for this ADR. Magnitudes in the tables are the maintainer's first-order estimates, labelled as such; step C1 replaces each with a pre-registered value from the sources.
