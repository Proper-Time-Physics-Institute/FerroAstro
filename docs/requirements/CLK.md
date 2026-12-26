<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# CLK — ISS clock-comparison viewer

**Scope.** The proper-time comparison between a clock on the ISS and a ground clock over a laser link (ACES/ELT), together with its 3D viewer. The program is decided by [ADR-0023](../adr/0023-iss-clock-comparison-viewer.md) (proposed 2026-12-25; founder decisions V-1…V-4 of 2026-12-25 and V-5…V-9, W-1…W-3, X-1 and X-2 of 2026-12-26). It sits outside the Mercury ladder: no ladder milestone waits on it, and these requirements change no existing requirement. Every status starts as `draft`. Expected values are pre-registered with provenance before the code they test (ADR-0004, ADR-0015).

---

### CLK-001 — Clock model in the IAU 2000 / IERS 2010 framework

```yaml
id: CLK-001
title: "The ISS and ground clock rates follow the IERS Conventions 2010 ch. 10 to order c^-2"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL compute the proper time of a clock on the ISS and of a
  clock at a ground station relative to TCG and TT in the GCRS, to order c^-2,
  as dtau/dTCG = 1 - (U_E + U_tidal + v^2/2)/c^2. Here U_E is the Earth's
  potential including at least J2, and U_tidal is the Sun and Moon tidal
  potential. The ground clock SHALL use its site's gravity-plus-rotation
  potential with L_G as defined by IAU 2000 B1.9. The model SHALL state the
  terms it neglects and their size.
acceptance: >-
  Tests read the closed-form rates for a circular orbit and an eccentric
  two-body orbit, and the station-height term, from tests/vectors/clk.toml.
  They reproduce each within its pre-registered tolerance in f64 and
  double-double. The PHY-022 GPS monopole values are reproduced by the CLK
  accumulator.
source: >-
  ADR-0023 (Decision Outcome 1); IERS Conventions 2010 (TN 36) ch. 10;
  Ashby, Living Rev. Relativ. 6, 1 (2003); IAU 2000 resolutions B1.3-B1.5,
  B1.9.
parent: null
related: [CLK-002, PHY-022]
notes: >-
  The magnitudes in ADR-0023 are maintainer first-order estimates and are not
  oracles. Step C1 pre-registers each value from the cited papers.
```

### CLK-002 — Separate terms, each with a stated accuracy

```yaml
id: CLK-002
title: "Each clock and link term is a separate output with its accuracy and provenance"
status: draft
criticality: high
verification: test
statement: >-
  The CLK engine SHALL output separately, for each sample time:
  - the ISS velocity term;
  - the monopole potential difference;
  - the J2 (and any higher zonal) term;
  - the station height term;
  - the tidal term;
  - the link terms: one-way light time, motion asymmetry, Sagnac, Shapiro
    and the tropospheric asymmetry.
  It SHALL output two sums, defined as follows. The clock-offset sum is the
  integral of the rate terms (velocity, monopole, J2, station height,
  tidal) from the start of the displayed day to each sample time, as the
  ISS-minus-ground proper-time offset. The link-correction sum, at each link
  event, is the motion asymmetry plus Sagnac, Shapiro and the tropospheric
  asymmetry. The one-way light time is output but is in neither sum, since
  the time transfer takes it from the measured two-way range.
  Each term SHALL carry a stated accuracy, the larger of its model truncation
  and its propagated input error, and the vector ID of its pre-registered
  check.
acceptance: >-
  A test checks that each sum equals its defined terms within the rounding
  bound, and that the light time is in neither.
  The Sagnac and Shapiro terms match their closed forms on synthetic
  geometry (clk.toml). Each term's accuracy field is present and positive,
  and a term whose inputs are perturbed by their stated errors changes by no
  more than its stated accuracy.
source: >-
  ADR-0023 (Decision Outcome 1, accuracy statement); founder decision V-3
  (2026-12-25).
parent: CLK-001
related: [CLK-001, CLK-006]
notes: >-
  The troposphere is not a relativistic term. It is included because its
  asymmetry between the up and return legs enters the time transfer.
```

### CLK-003 — Daily job: TLE pin, SGP4 arc, fit and age stamp

```yaml
id: CLK-003
title: "A daily job fits FerroAstro's orbit to a one-day SGP4 arc of a pinned CelesTrak TLE and stamps the page with the data age"
status: draft
criticality: high
verification: test
statement: >-
  A job on the host SHALL run once a day and SHALL:
  - fetch the latest ISS TLE from CelesTrak, download-only, recording its
    SHA-256 and retrieval time in the host's dated provenance log, and never
    commit it;
  - refuse a TLE older than 24 hours at the run's start;
  - evaluate the CLK-007 SGP4 every 60 s over the 24 hours from the TLE
    epoch, rotate the positions TEME to GCRS with the M7 chain, and fit the
    six components of FerroAstro's GCRS state at the TLE epoch to them by
    weighted least squares, with the geocentric force set (Earth monopole,
    J2-J4, Sun and Moon from DE440; no drag);
  - report the fit's residual RMS, covariance and condition estimate, and
    the orbit error budget of ADR-0023 section 2;
  - write the page with derived results only, never the TLE lines, stamped
    with the TLE epoch, the run time, the data age and the TLE's SHA-256
    prefix.
  Daily TLE pins are automatic and need no per-TLE founder sign-off; the
  source, CelesTrak, is signed off (W-1).
acceptance: >-
  A test runs the job on a pinned test TLE (a near-Earth case of Appendix D
  of AIAA 2006-6753, registered in sgp4.toml) with a fixed run time, and
  checks: the fit residual RMS and the fitted state against the values
  pre-registered in clk.toml; the page's age stamp, TLE epoch and hash
  prefix; and that no TLE line appears in the page. A test refuses a TLE
  older than 24 hours, and a hash that does not match the provenance log,
  each with a stable FA-E code.
source: >-
  ADR-0023 (Decision Outcome 2); founder decisions V-2 (2026-12-25), V-5
  "TLE at epoch", V-7 "Full model later", W-1 "CelesTrak, download-only
  (Recommended)", W-2 "24 h (Recommended)", X-1 "Fit to an SGP4 arc
  (Recommended)" and X-2 "Republish results daily (Recommended)"
  (2026-12-26).
parent: null
related: [CLK-002, CLK-005, CLK-006, CLK-007, DEP-017]
notes: >-
  The fit replaces the state taken at the TLE epoch, whose velocity error of
  about 1 m/s gives about 260 km/day along track. A full atmosphere model is
  a later step with its own ADR. Space-Track is not used.
```

### CLK-004 — Stations, detector cone and link windows

```yaml
id: CLK-004
title: "Link windows follow from cited station coordinates, elevation masks and the detector cone"
status: draft
criticality: medium
verification: test
statement: >-
  The stations SHALL be every ELT ground station named in ADR-0023 §3
  (Wettzell, Graz, Herstmonceux, Potsdam, Zimmerwald), plus Grasse (MeO),
  which SHALL be labelled "T2L2 station, not ELT" wherever it is shown. Their
  coordinates
  SHALL come from a pinned public source (ILRS site logs or ITRF2020 SLR
  solutions) whose terms have been checked. The detector cone
  half-angle and the elevation masks SHALL each be cited. A station SHALL be
  in the link exactly when four conditions hold together, as in ADR-0023
  section 3: the ISS is above the station's elevation mask; the station is
  inside the detector cone; the station's own tracking limits allow it; and
  the line of sight clears the Earth. The pass and link
  window edges SHALL be located by root finding with a stated time
  tolerance.
acceptance: >-
  On synthetic overhead and low-elevation passes, the window edges match
  independently computed geometry within the stated tolerance. A station
  just outside the cone or below the mask is excluded. Every output that
  names Grasse carries its label.
source: >-
  ADR-0023 (Decision Outcome 3); founder decisions V-4 (2026-12-25) and
  V-9 "all ELT stations" and W-3 "Add, labelled" (2026-12-26); ELT papers
  cited in ADR-0023.
parent: null
related: [CLK-003, CLK-005]
notes: >-
  Until a mask value is cited, the viewer may show a labelled assumption and
  never an unlabelled number.
```

### CLK-005 — Earth orientation chain with a stated error

```yaml
id: CLK-005
title: "CLK uses the M7 GCRS-ITRS chain and states its error"
status: draft
criticality: medium
verification: test
statement: >-
  The rotations between GCRS, ITRS and TEME used by CLK SHALL be the M7
  chain (ADR-0018, PHY-024 to PHY-027) with the pinned EOP; no interim chain
  is used. TEME SHALL be built with GMST 1982 as AIAA 2006-6753 defines it,
  through a gmst82 routine added to ferroastro-erfa by the ERFA 2.0.1 route
  with its own pre-registered t_erfa_c values; GMST06 SHALL NOT be
  substituted. The error of the chain SHALL be stated, from M7's registered
  bounds, as an angle and as its effect on station position, on the initial
  state, on link window times and on each link term.
acceptance: >-
  A test checks that every CLK rotation goes through the M7 functions and
  that the stated error equals the bound derived from M7's registered rows
  over the viewer's span. CLK code that uses the chain waits for M7's exit.
source: >-
  ADR-0023 (what exists, plan); founder decision V-6 "Port M7 first"
  (2026-12-26); ADR-0018.
parent: null
related: [CLK-004, PHY-024, PHY-025, PHY-026, PHY-027]
notes: >-
  TEME follows Vallado et al. 2006 (AIAA 2006-6753), which defines it
  through GMST82; M7 itself has GMST06 only.
```

### CLK-006 — The page: derived results only, labels, provenance and data age

```yaml
id: CLK-006
title: "The daily page shows only engine outputs, labelled, with provenance and data age, and no source data"
status: draft
criticality: medium
verification: test
statement: >-
  The page SHALL be one HTML file generated by the daily job, with the
  engine's outputs embedded as one JSON document. It SHALL show only engine
  outputs: the ISS track, the stations, the cone, the link windows and the
  per-term clock curves with their accuracy bands. It SHALL label every
  assumption and Grasse, SHALL give each curve's requirement and vector ID,
  and SHALL show the data age. No maintainer estimate SHALL be shown as a
  result, and no TLE line or other source data SHALL appear. The globe
  SHALL be three.js (MIT), imported as the module build at an exact pinned
  cdnjs version, with hand-written camera controls.
acceptance: >-
  A test generates the page for a fixed scenario and parses it. It checks
  that every number in the JSON equals the engine's output for that
  scenario (by its digest), that every assumption and Grasse carry their
  labels, that each curve names its requirement and vector ID, that the
  data age is present, that no TLE line appears, and that the only external
  script is the pinned three.js module URL.
source: >-
  ADR-0023 (Decision Outcome 4); founder decisions V-1 (2026-12-25), V-8
  "three.js; all ELT stations" and X-2 "Republish results daily
  (Recommended)" (2026-12-26).
parent: null
related: [CLK-002, CLK-003, API-004]
notes: >-
  A wasm build for interactive what-if runs is a later option, following
  the ferroastro-viewer ABI pattern (API-004); the first release needs none.
```

### CLK-007 — Clean-room SGP4 against the published verification cases

```yaml
id: CLK-007
title: "A clean-room SGP4 reproduces the published verification cases of Vallado et al. 2006"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide an SGP4 propagator written from Hoots and Roehrich
  1980 (Spacetrack Report No. 3) and Vallado, Crawford, Hujsak and Kelso
  2006 (AIAA 2006-6753) only, without reading any SGP4 source code whose
  licence has not been checked and found permissive. Of AIAA 2006-6753
  only the text, the equations, Appendix D (test TLEs) and Appendix E
  (TCPPVER.OUT results) SHALL be read; "Appendix F - Computer Code Listing"
  SHALL NOT be read. The publication SHALL be the PDF distributed at
  celestrak.org/publications/AIAA/2006-6753/, pinned by SHA-256 with its
  retrieval date and revision line; the constants SHALL be WGS-72 and the
  operating mode the one Appendix E states, including its Lyddane choice.
  It SHALL output TEME
  position and velocity, and SHALL report the published error conditions
  as typed errors with stable FA-E codes.
acceptance: >-
  The near-Earth test TLEs of Appendix D, with their Appendix E results, are
  registered in tests/vectors/sgp4.toml before any SGP4 code, as data, with
  the publication's hash, WGS-72 and the mode recorded. A reading note
  records the page range read, which stops before Appendix F. The implementation reproduces each case's
  positions and velocities within the paper's comparison precision, and
  each published error case with its error code. The deep-space cases are
  registered as out of scope until a later step.
source: >-
  ADR-0023 (Decision Outcome 2); founder decision V-5 "TLE at epoch"
  (2026-12-26); Hoots and Roehrich 1980; Vallado et al. 2006.
parent: null
related: [CLK-003]
notes: >-
  The 2006 authors place no licence on their code and ask only for citation;
  without a licence it is not read (founder rule, 2026-12-26). SGP4 is
  astrodynamics, so it lives in FerroAstro, not ferro-fidelity.
```
