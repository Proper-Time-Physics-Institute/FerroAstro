---
status: proposed
date: 2026-12-25
decision-makers: founder (request and V-1 to V-4, 2026-12-25, questionnaire answers to the maintainer session); questions V-5 to V-9 open
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# An ISS clock-comparison viewer: proper time on the ISS against a ground clock over a laser link

Related: [ADR-0004](0004-test-vector-provenance-format.md) (vector provenance), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md) (oracles, data pins), [ADR-0015](0015-evidence-gated-merges.md) (evidence-gated merges), [ADR-0016](0016-comparison-models.md) (comparison models), [ADR-0018](0018-earth-orientation-in-ferroastro-erfa.md) (M7 Earth orientation), [ADR-0021](0021-orekit-port.md) (Orekit port lane); [docs/viewer/DESIGN.md](../viewer/DESIGN.md) (the existing orbit viewer, API-004); PHY-022 (three-clock diagnostic), PHY-024…PHY-027 (Earth orientation), DEP-017 (data pins); requirement family [CLK](../requirements/CLK.md).

## Context and Problem Statement
The founder asked on 2026-12-25 (verbatim): *"I want an orbital viewer that can show an atomic clock on the iss with a communication downlink cone that a laser comm terminal can do a comparison of the atomic clock onboard the iss and on the ground"*.

This is the measurement of ESA's Atomic Clock Ensemble in Space (ACES). ACES installed a cold-atom caesium clock (PHARAO) and a hydrogen maser on the ISS in 2025. It compares them with ground clocks over a microwave link and over the optical European Laser Timing (ELT) link, which uses ground satellite-laser-ranging (SLR) stations such as Wettzell and Grasse ([1]–[4]). The clock on the ISS runs slow against a ground clock by about 24 µs per day. That is the sum of the velocity time dilation (about −28 µs/day) and the gravitational blueshift relative to the geoid (about +4 µs/day); the derivation is below. Each term is a proper-time effect, so the viewer is a natural Proper-Time Physics instrument.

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
* **V-4 Ground and cone.** "ACES-style stations (Recommended)": real ACES/ELT laser-ranging stations (for example Wettzell and Grasse) from public coordinates. The cone shows the terminal's field of view and elevation mask, with passes and link windows highlighted.

## Decision Drivers
* Every number shown comes from a FerroAstro computation and is pre-registered with provenance before the code that produces it (ADR-0004, ADR-0015). The page shows each term's stated accuracy next to its value.
* The proper-time framework is the IAU 2000 resolutions (B1.3, B1.4, B1.5, B1.9) as written into the IERS Conventions 2010, chapter 10 [5]. This is the framework ACES itself uses [1], [6].
* Clean room: the work is built from papers and the IERS Conventions. No SOFA file is read. ERFA code enters only through the existing `ferroastro-erfa` port (LIC-004). Orekit is not used outside the port lane (ADR-0021).
* Downloaded data follow the existing data policy: pinned by SHA-256 and never committed unless their terms allow it (DEP-017, LIC-003).
* The viewer is a comparison and outreach instrument outside the Mercury ladder. No milestone waits on it.

## Considered Options
1. A new `CLK` program outside the ladder, with its own requirement family and a separate wasm crate that reuses the existing viewer's ABI conventions. **Chosen.**
2. Extend `ferroastro-viewer` (API-004) with an Earth mode. Rejected: that viewer's ABI, metadata and tests are built around the Mercury ladder (ABI version 3). An Earth/ISS mode would add a second, unrelated physics domain to one engine and one ABI.
3. A page that computes its own orbit and clock terms in JavaScript. Rejected: it would bypass FerroAstro's tested physics and its stated accuracies, which are the point of the request.

## Decision Outcome
Chosen: option 1, the **CLK program**.

### 1. Physics: the clock model
**Framework.** Coordinate time is TCG in the GCRS. The ground clock and the ISS clock each keep proper time τ. The model follows the IERS Conventions 2010 §10.1–10.2 [5] and Ashby [7] to order c⁻². Over the averaging times the page shows, the c⁻⁴ terms are below 10⁻¹⁸ and are neglected; the error budget states this. A clock at GCRS position x with velocity v has

dτ/dTCG = 1 − [U_E(x) + U_tidal(x) + v²/2] / c²,

where U_E is the Earth's potential as a positive depth, including J₂ (and J₃, J₄ as listed below), and U_tidal is the Sun and Moon tidal potential. A ground clock at rest on the rotating Earth uses the same expression, with v = ω × x and the Earth's gravity potential at its site. Equivalently, it uses dτ/dTT = 1 + L_G − W(x)/c², where W is the gravity-plus-rotation potential and L_G = 6.969290134 × 10⁻¹⁰ = W₀/c² is defining (IAU 2000 B1.9). Every term below is a separate output of the engine, so the page can show each one with its accuracy.

**Magnitudes for the ISS.** These are first-order estimates by the maintainer, for a near-circular orbit of radius r ≈ 6 798 km (altitude about 420 km) and v ≈ 7.66 km/s. Step C1 replaces each with a value pre-registered from the cited papers.

| Term | Expression | Fractional rate | Per day |
|---|---|---|---|
| Velocity dilation, ISS | −v²/(2c²) | −3.26 × 10⁻¹⁰ | −28.2 µs |
| Monopole potential, ISS minus geoid | (L_G − GM/(rc²)), with W₀ inside L_G | +4.45 × 10⁻¹¹ | +3.85 µs |
| Net ISS clock against TT (geoid) | sum of the two | −2.82 × 10⁻¹⁰ | −24.3 µs |
| J₂ in the ISS potential | (GM/rc²) J₂ (R/r)² P₂(sin φ) | ±3 × 10⁻¹³, twice per orbit | tens of ns, periodic |
| Orbit eccentricity (e ≈ 5 × 10⁻⁴) | periodic term 2√(GMa) e sin E / c² | — | ≈ 0.6 ns amplitude per orbit |
| Ground station above the geoid (Wettzell ≈ 0.6 km, Grasse/Calern ≈ 1.3 km) | g h / c² | 7 × 10⁻¹⁴ to 1.4 × 10⁻¹³ | 6 to 12 ns |
| Sun and Moon tidal potential | U_tidal difference across the baseline | ≲ 10⁻¹⁶ | sub-ns |

**The laser link (ELT).** The ground station fires a laser pulse at the ISS and records its emission time on the ground clock. The ISS detector records the arrival time on the ACES clock, and the retroreflector returns the pulse for a two-way range [3], [4]. The time offset is the difference of the arrival time and the emission time plus the one-way light time. The light time is taken from the two-way range with these corrections:

| Term | Expression | Size for the ISS |
|---|---|---|
| One-way light time | ρ/c, with ρ = 420 km (zenith) to about 2 000 km (low elevation) | 1.4 to 7 ms. Cancels in the two-way range to first order. |
| Motion during the round trip | about (ρ̇/c)(ρ/c), from the asymmetry between the up leg and the return | up to about 0.1 µs; must be modelled |
| Sagnac (Earth rotation during transit) | ω · (x_g × x_s) / c², with ω the Earth's angular velocity | a few ns overhead, up to tens of ns at low elevation |
| Shapiro delay in the Earth's field | (2GM/c³) ln[(r_g + r_s + ρ)/(r_g + r_s − ρ)] | 4 to 9 ps |
| Troposphere (optical, not relativistic) | mapped zenith delay [5, ch. 9] | about 8 ns at zenith. Cancels in the two-way range to first order; the asymmetry is modelled. |

**Accuracy statement.** Every term carries an accuracy. That accuracy is the larger of two numbers: the model truncation, stated from the cited paper's next order, and the propagation of the input errors (orbit, station, Earth orientation) through the term's partial derivatives. A position error δr of 1 km changes GM/(rc²) by about 1 × 10⁻¹³ (8 ns/day). The page shows this budget next to each term.

**What exists, and what is missing.**

| Need | Status |
|---|---|
| TT, TCG, TAI, UTC; L_G | Exists: `ferroastro-time`, and `tttcg`/`tcgtt`/`elg` in `ferroastro-erfa` |
| Leap seconds and UT1−UTC | Exists: USNO pins (FA #105) |
| GCRS ↔ ITRS (precession, nutation, Earth rotation angle, polar motion) | Partly: `pmat06` exists. Nutation, the Earth rotation angle, polar motion and the CIO chain are M7 (ADR-0018), not yet ported. See V-6. |
| Geocentric J₂ | Exists as a rung force for a central body. It needs a geocentric LEO configuration with J₃ and J₄ and an Earth pole from Earth orientation. |
| Drag, solar radiation pressure | Missing. Drag is the dominant along-track error at 420 km (V-7). |
| Proper-time accumulation along the orbit | Exists for a monopole potential (PHY-022, the `s` clock). It needs the J₂ potential term and the separate per-term outputs. |
| Link geometry, link terms, stations | Missing. New in the CLK crate. |
| 3D globe page | Missing (V-8). |

### 2. Orbit
The ISS is propagated with FerroAstro's integrators (V-2), using a geocentric force set: the Earth's monopole, J₂ (and J₃/J₄), Sun and Moon third-body terms from DE440, and, if V-7 chooses it, a drag model. The initial state comes from a pinned, dated source (V-5). The span shown is bounded: the page shows the state's epoch and the propagation's age, and the orbit error budget grows with that age. The options for the initial state, with their terms:
* **NASA ISS trajectory data (CCSDS OEM).** NASA's Flight Operations Directorate publishes the predicted ISS trajectory as an OEM file in the J2000 frame, updated several times a week. data.nasa.gov lists the dated snapshots with licence "us-pd" (US public domain) [8]. It can be pinned by SHA-256 and, as US government work, even committed.
* **A two-line element set (TLE) converted at its epoch.** This needs an SGP4 implementation, whose licence and clean-room route are unchecked. CelesTrak's and Space-Track's redistribution terms differ, and Space-Track's user agreement restricts redistribution. TLE accuracy is about 1 km.
* **A pinned historical ephemeris file**, for a fixed demo span. It has the same source and terms as the first option.

### 3. Ground stations and the link cone
* **Coordinates.** The ILRS station site logs [9] and the ITRF2020 SLR station solutions [10] give each station's position and velocity. Their terms are checked at step C2 before pinning. Under V-4, the first stations are Wettzell (WLRS/SOS-W) and Grasse (MéO, Calern); the ELT ground segment lists more [4].
* **The cone.** The ELT detector has a wide field of view: a receiver configuration with uniform sensitivity over 120° is reported [3]. The cone is drawn from the ISS at the detector's half-angle, along its pointing direction (nadir unless the source states otherwise). A ground station is in the link when four conditions hold together:
  - the ISS is above the station's elevation mask;
  - the station lies inside the detector cone;
  - the station's own tracking limits allow it;
  - the ISS is in view of the station.
  
  The ELT documents give the elevation masks used for ISS tracking [3], [4]; each value is cited at C2. Until then the page shows a labelled assumption, never an unlabelled number. Pass and link windows are computed by the engine with event location (ferro-fidelity roots) and drawn as highlighted arcs.

### 4. Viewer architecture
* **Engine.** A new crate, `ferroastro-clockviewer` (name provisional), is built like `ferroastro-viewer`. It compiles to a `wasm32-unknown-unknown` module with **no imports** and a small `extern "C"` ABI (prefix `fcv_`) that takes and returns `i32`, `u32` and `f64`, with pointer-and-length results into the module's memory. It composes the existing crates and writes no new force model outside the CLK scope. A native build of the same crate produces the pre-registered vectors and digests.
* **Data products the page reads:**
  - the ISS track, in GCRS and ITRS;
  - station positions;
  - pass and link windows;
  - the cone geometry at each sample;
  - the per-term clock-offset time series (each term, its sum and its accuracy).
* **Page.** The page is a single HTML file published as a private artifact (V-1). The 3D globe library is the subject of V-8. The candidates are:
  - **plain WebGL** with no dependency, as in DESIGN.md §10;
  - **three.js** (MIT), loaded from an allowed CDN at a pinned version;
  - **CesiumJS** (Apache-2.0). Its default imagery and terrain need a Cesium ion token, so it would run with offline imagery only.
  
  Coastlines come from Natural Earth (public domain). The page shows:
  - the globe;
  - the ISS track and current position;
  - the stations, with their masks;
  - the detector cone;
  - highlighted link windows;
  - a clock panel with stacked curves of each term over time (velocity, monopole, J₂, station height, Sagnac, light-time asymmetry, Shapiro) and their sum. Each curve carries its accuracy band and its provenance (requirement ID and vector ID) in a tooltip.
* **Labels.** Values that are maintainer estimates (this ADR's table) are never shown as results. The page shows only engine outputs. Assumptions such as an uncited mask are labelled.

### 5. Requirements, vectors, plan
Requirements CLK-001 to CLK-006 ([CLK.md](../requirements/CLK.md)), all `draft`:
- **CLK-001:** the clock model and its framework.
- **CLK-002:** per-term outputs with stated accuracy.
- **CLK-003:** the orbit, with its initial-state pin and its age budget.
- **CLK-004:** stations, cone and link windows.
- **CLK-005:** the Earth-orientation chain, with its stated error.
- **CLK-006:** the viewer ABI and labelling.

The vector plan: `tests/vectors/clk.toml` pre-registers the magnitudes above from the papers ([1], [5], [6], [7]), each with the paper's precision and a tolerance justified from it. Before any CLK code, it adds the GPS-style cross-check already derived in PHY-022 (a) and closed-form circular-orbit values.

**Plan (sub-steps; each is one PR, reviewed as usual):**
* **C0.** This ADR, CLK.md and the founder's answers to V-5 to V-9.
* **C1.** The error-model note and `clk.toml`: every term's closed form, magnitude and accuracy from the papers; the GPS and circular-orbit cross-checks; the station heights. Pre-registered before any code.
* **C2.** Data pins, each signed off by the founder:
  - the ISS initial-state source (V-5);
  - station coordinates (ILRS/ITRF), after their terms are checked;
  - the elevation masks and cone half-angle, cited.
* **C3.** The Earth-orientation chain chosen in V-6, and the geocentric LEO force set (J₂–J₄, Sun and Moon, and drag if V-7 chooses it), each with stated accuracy.
* **C4.** The CLK engine: the per-term proper-time accumulator (extending PHY-022's `s` clock with the J₂ potential and per-term outputs), the link geometry, the windows, the light-time, Sagnac and Shapiro terms; native vectors and a digest.
* **C5.** The wasm ABI (`fcv_`) and the page, published privately (V-1).
* **C6.** An optional comparison with published ACES/ELT results, if any are public by then, as a separate study.

## Consequences
* Good, because every number on the page is a tested FerroAstro output with its accuracy, and the physics is the proper-time framework the institute studies.
* Good, because the work reuses the time scales, the USNO pins, the propagator, PHY-022's clock accumulator and the viewer's no-import ABI pattern.
* Bad, because a faithful ground-to-ISS geometry needs Earth orientation (M7) earlier than planned, or an interim chain with a stated, larger error (V-6).
* Bad, because LEO propagation without drag degrades within hours to a day at 420 km, so the page must show the orbit's age and refresh from new pins (V-5, V-7).
* Neutral: the program is outside the ladder and changes no existing requirement or digest.

## Validation
Each CLK requirement has a test that reads its expected value by ID from `tests/vectors/clk.toml`. The per-term clock outputs are checked against closed forms on circular and eccentric two-body orbits, and against PHY-022's GPS values. The windows are checked against independently computed geometry on synthetic passes. The page itself is checked by inspection against the engine's digest outputs.

## Founder questions (open)
These are asked by the maintainer session as a questionnaire. Each has a recommendation.

* **V-5 ISS initial-state source.**
  - (a) **NASA ISS trajectory data (OEM)**, a dated snapshot pinned by SHA-256. It is US public domain [8], so it could be committed. *Recommended:* an official, precise state with clear terms.
  - (b) A TLE converted at its epoch. This needs an SGP4 implementation (licence and clean-room route unchecked), and its redistribution terms vary by source.
  - (c) A pinned historical ephemeris for a fixed demo span only.
* **V-6 Earth orientation before M7.**
  - (a) An interim chain from the existing `pmat06` plus the Earth rotation angle from the pinned UT1, with nutation and polar motion omitted. The stated error is about 0.6 km in station direction (17″ of nutation at the ISS radius), changing link times by under 0.1 s and the link terms at the ns level. It is upgraded when M7 lands. *Recommended:* it unblocks the viewer with an honest error.
  - (b) Pull the M7 ERFA port forward and wait for it.
  - (c) Use the OEM's own frame and a rotation-only Earth model for display, with no stated error. Not recommended.
* **V-7 Drag for the ISS.**
  - (a) No drag. Re-initialise from a fresh OEM pin per session, and show the orbit's age with a growing error budget. *Recommended* for C3; drag needs atmosphere-model data and its own terms check.
  - (b) A simple exponential atmosphere with a fitted ballistic coefficient, labelled as approximate.
  - (c) A full atmosphere model (NRLMSISE-class), as a later step with its own ADR.
* **V-8 Globe library.**
  - (a) **three.js** (MIT) from cdnjs at a pinned version, with Natural Earth coastlines. *Recommended:* a mature 3D scene graph, permissive, no account or token.
  - (b) Plain WebGL with no dependency, as in DESIGN.md §10. Most work.
  - (c) CesiumJS (Apache-2.0) with offline imagery only. Its full globe needs an ion token.
* **V-9 Scope of the first release.**
  - (a) The two ELT stations (Wettzell, Grasse) and one ISS state, with a one-day view. *Recommended.*
  - (b) Every ELT ground station from the start.
  - (c) Also the ACES microwave-link stations.

## Sources
1. L. Cacciapuoti et al., "Atomic Clock Ensemble in Space", arXiv:2411.02912 (2024); and L. Cacciapuoti, C. Salomon, "Space clocks and fundamental tests: the ACES experiment", Eur. Phys. J. Spec. Top. 172, 57–68 (2009).
2. ESA, "ACES — Atomic Clock Ensemble in Space", mission page (esa.int), and "ACES finds its home in orbit" (April 2025).
3. U. Schreiber et al., "The European Laser Timing (ELT) experiment on board ACES", ILRS 18th Laser Ranging Workshop (2013), and TUM ELT technical notes TUM-TN-003 (Technical University of Munich, asg.ed.tum.de).
4. "The European Laser Timing Experiment and Data Center", ILRS 17th Laser Ranging Workshop, session 13; and the ELT detector papers of I. Procházka and co-workers (ILRS workshops 2011–2017). Exact titles are an entry check at C1.
5. G. Petit, B. Luzum (eds.), IERS Conventions (2010), IERS Technical Note 36, ch. 9 (tropospheric model) and ch. 10 (general relativistic models for space-time coordinates and equations of motion).
6. E. Savalle et al., arXiv:1907.12320 (2019), on the ACES gravitational-redshift test; and the ACES time-transfer modelling papers of the SYRTE group (P. Wolf, P. Delva and co-workers). Exact references are an entry check at C1.
7. N. Ashby, "Relativity in the Global Positioning System", Living Rev. Relativ. 6, 1 (2003).
8. NASA, ISS trajectory data (CCSDS OEM, J2000), data.nasa.gov datasets `iss-coords-*`, licence us-pd.
9. ILRS, station site logs (ilrs.gsfc.nasa.gov).
10. Z. Altamimi et al., ITRF2020 (IGN, itrf.ign.fr), SLR station solutions.

Sources 1, 3, 5, 7 and 8 were located on 2026-12-25; the bibliographic details of 4 and 6 are entry checks at C1. No source code was read for this ADR. Magnitudes in the tables are the maintainer's first-order estimates, labelled as such; step C1 replaces each with a pre-registered value from the sources.
