<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# CLK — ISS clock-comparison viewer

**Scope.** The proper-time comparison between a clock on the ISS and a ground clock over a laser link (ACES/ELT), together with its 3D viewer. The program is decided by [ADR-0023](../adr/0023-iss-clock-comparison-viewer.md) (proposed 2026-12-25; founder decisions V-1…V-4 of 2026-12-25 and V-5…V-9, W-1…W-3, X-1, X-2, Y-1…Y-4 and Z-1…Z-3 of 2026-12-26). It sits outside the Mercury ladder: no ladder milestone waits on it, and these requirements change no existing requirement. Every status starts as `draft`. Expected values are pre-registered with provenance before the code they test (ADR-0004, ADR-0015). CLK-001, CLK-002, CLK-004, CLK-005, CLK-007 and CLK-008 are physics and stay in FerroAstro. CLK-003 and CLK-006 describe the app in the private repository relativistic-dynamics (Y-2): they move there with the app, whose tests cite them, and are then marked `retired` here with a pointer.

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
  accumulator. A test reads the model's neglected-terms table (from
  clk.toml) and fails unless it names each neglected term (the c^-4 terms,
  the higher zonals beyond J4, the tidal terms below the stated level) with
  a size, and each size is below the smallest stated accuracy of the terms
  shown.
source: >-
  ADR-0023 (Decision Outcome 1); IERS Conventions 2010 (TN 36) ch. 10;
  Ashby, Living Rev. Relativ. 6, 1 (2003); IAU 2000 resolutions B1.3-B1.5,
  B1.9.
parent: null
related: [CLK-002, PHY-022]
notes: >-
  The magnitudes in ADR-0023 are maintainer first-order estimates and are not
  oracles. Step C1 pre-registered each value from the cited papers in
  tests/vectors/clk.toml, with the derivations in
  docs/validation/clk-error-model.md. Station heights and coordinates are not
  registered there: they wait on the C3 terms check (Z-3).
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
  event, is the net contribution of each link term to the two-way midpoint
  time transfer (Blanchet et al. 2001, eq. 11): the Sagnac term, the
  tropospheric asymmetry, and half the up-minus-down difference of the
  motion and Shapiro terms. The last two cancel to order c^-2 and below 1 ps
  respectively (docs/validation/clk-error-model.md section 4), so they are
  output with their one-way sizes but enter the sum only as that net
  difference. The one-way light time is output but is in neither sum, since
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

### CLK-003 — App: TLE fetch, cache, 24 h refusal and age stamp

```yaml
id: CLK-003
title: "Each run of the app fetches its own CelesTrak TLE within the usage policy, refuses one older than 24 h and shows the data age"
status: draft
criticality: high
verification: test
statement: >-
  The app SHALL fetch the ISS TLE from CelesTrak on each run, requesting the
  single ISS element set, at most once per CelesTrak update. It SHALL keep a
  local cache with a two-hour time-to-live in the user's cache directory,
  outside the repository, and its .gitignore SHALL exclude any in-tree
  cache, so that no TLE is committed or redistributed. It SHALL refuse a TLE
  whose epoch is more than 24 hours before the run starts, with a stated
  error. It SHALL record the TLE's SHA-256 and retrieval time in its log, and
  SHALL show the TLE epoch, the run time, the data age and the hash prefix
  on the page, never the TLE lines.
acceptance: >-
  The app's tests use a local stub server in place of CelesTrak. They check
  that:
  - a first run fetches once;
  - a second run within the TTL uses the cache without a request;
  - a run after the TTL fetches again;
  - a TLE 24 h + 1 s old is refused with the stated error;
  - the cache path is outside the repository and matched by .gitignore;
  - the page's age stamp, TLE epoch and hash prefix equal the run's values;
  - no TLE line appears in the page or the result JSON.
source: >-
  ADR-0023 (Decision Outcome 2, TLE handling); founder decisions W-1
  "CelesTrak, download-only (Recommended)", W-2 "24 h (Recommended)", Y-1,
  Y-2 and Y-3 "Rust server + browser UI (Recommended)" (2026-12-26);
  CelesTrak usage policy.
parent: null
related: [CLK-006, CLK-007, CLK-008, DEP-017]
notes: >-
  This requirement moves with the app to relativistic-dynamics, and is
  verified there. The two-hour TTL is checked against the usage policy text
  at C3. Space-Track is not used.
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
  coordinates SHALL come from a public source (ILRS site logs or ITRF2020
  SLR solutions), and the derived coordinates SHALL be committed, to
  clk.toml and to the app, only after the C3 terms check has found this
  allowed. Until then no station coordinates SHALL be shipped, and the
  station outputs (stations, cone footprints, link windows and link terms)
  SHALL be off and labelled as waiting on the terms check. The detector cone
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
  names Grasse carries its label. A test checks that the station list has
  exactly six stations, exactly one of them (Grasse) labelled "T2L2
  station, not ELT", and that the five others are the ELT stations of
  ADR-0023 section 3. A test checks that, with no committed
  coordinates, the station outputs are off and labelled, and that no
  coordinate value is present.
source: >-
  ADR-0023 (Decision Outcome 3); founder decisions V-4 (2026-12-25) and
  V-9 "all ELT stations", W-3 "Add, labelled" and Z-3 "Commit if allowed"
  (2026-12-26); ELT papers cited in ADR-0023.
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

### CLK-006 — App: localhost server and page

```yaml
id: CLK-006
title: "The app serves its page on 127.0.0.1 by default and shows only computed results, labelled, with provenance and data age"
status: draft
criticality: medium
verification: test
statement: >-
  The app SHALL be one Rust binary, run with cargo run. It SHALL depend on
  the FerroAstro crates pinned by git rev to one full commit SHA, with its
  Cargo.lock committed. Its server SHALL bind to 127.0.0.1 only unless
  another address is given by an explicit flag, and SHALL have no write
  endpoint. The page SHALL show only results computed by FerroAstro for the
  run: the ISS track, the stations, the cone, the link windows, and the
  per-term clock curves with their accuracy bands. It SHALL label every
  assumption and Grasse, SHALL give each curve's requirement and vector ID,
  and SHALL show the data age. No maintainer estimate SHALL be shown as a
  result. three.js (MIT) SHALL be vendored as the module build at an exact
  pinned version, with its licence text and recorded SHA-256 values; camera
  controls are hand-written. The app SHALL be licensed Apache-2.0, with a
  LICENSE file and SPDX headers, and SHALL be checked by a CI workflow
  (fmt, clippy, tests, cargo-deny) on push and pull request. Until the C3
  terms check allows station coordinates (CLK-004), the page SHALL show no
  station feature and SHALL say why.
acceptance: >-
  The app's tests check that:
  - the server's default listener is 127.0.0.1, and no other interface is
    used without the flag;
  - no route accepts a write;
  - for a fixed run, every number in the result JSON equals the FerroAstro
    output (by digest);
  - the page carries the labels, the provenance IDs and the data age;
  - the vendored three.js files match their recorded SHA-256 values, and
    their MIT licence text is present;
  - Cargo.toml pins every FerroAstro dependency by full rev;
  - every app file carries an Apache-2.0 SPDX header (reuse lint), and
    cargo-deny passes;
  - with no committed station coordinates, the page has no station layer
    and shows the waiting label.
  The CI workflow runs these tests.
source: >-
  ADR-0023 (Decision Outcome 4); founder decisions V-1 (2026-12-25), V-8
  "three.js; all ELT stations", Y-1, Y-2, Y-3, Z-1 "Apache-2.0
  (Recommended)", Z-2 "Small workflow (Recommended)" and Z-3 "Commit if
  allowed" (2026-12-26).
parent: null
related: [CLK-002, CLK-003, API-004]
notes: >-
  This requirement moves with the app to relativistic-dynamics, and is
  verified there. Vendoring was chosen over cdnjs so that the page renders
  offline and its bytes cannot change (ADR-0023 section 4).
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
  2006 (AIAA 2006-6753) only. No SGP4 source code in any language SHALL be
  read. This includes Appendix F of AIAA 2006-6753, every port derived from
  it (including permissively licensed ones), and Orekit's SGP4/SDP4. It holds
  until an ADR-0021-style licence check has cleared a named source; none is
  cleared. Of AIAA 2006-6753
  only the text, the equations, Appendix D (test TLEs) and Appendix E
  (TCPPVER.OUT results) SHALL be read; "Appendix F - Computer Code Listing"
  SHALL NOT be read. The publication SHALL be the PDF distributed at
  celestrak.org/publications/AIAA/2006-6753/, pinned by SHA-256 with its
  retrieval date and revision line; the constants SHALL be WGS-72 and the
  operating mode the one Appendix E states, including its Lyddane choice.
  It SHALL output TEME
  position and velocity, and SHALL report the published error conditions
  as typed errors with stable FA-E codes. Phased (founder decision
  2026-12-30, "Phase it: 4 cases first"; ADR-0023 amendment of 2026-12-30):
  the first step provides the near-Earth branch, verified for catalogue
  numbers 5, 6251, 29238 and 88888 only. Until the open items of that
  amendment are settled it does not report the published error conditions:
  it returns FA-E1804 only where an equation becomes undefined, and
  otherwise returns a state, which for the deferred cases 28057 and 29141
  is outside tolerance.
acceptance: >-
  The near-Earth test TLEs of Appendix D, with their Appendix E results, are
  registered in tests/vectors/sgp4.toml before any SGP4 code, as data, with
  the publication's hash, WGS-72 and the mode recorded. A reading note
  records the page range read, which stops before Appendix F. The
  implementation reproduces each case's positions within 1e-6 km and
  velocities within 2e-9 km/s (founder decision 2026-12-28, ADR-0023
  amendment), and
  each published error case with its error code. The deep-space cases are
  registered as out of scope until a later step. Phased (founder decision
  2026-12-30, "Phase it: 4 cases first"; ADR-0023 amendment of 2026-12-30):
  the first step meets this for catalogue numbers 5, 6251, 29238 and 88888;
  22312, 28057, 28350, 28872 and 29141 and the published error cases wait on
  the open items listed in that amendment (low-eccentricity drag guard, error
  and decay thresholds and codes, option 'a'). The deferred cases are not
  refused; what each returns today is recorded in that amendment and pinned
  by the CLK-007 test.
source: >-
  ADR-0023 (Decision Outcome 2); founder decision V-5 "TLE at epoch"
  (2026-12-26); Hoots and Roehrich 1980; Vallado et al. 2006.
parent: null
related: [CLK-003]
notes: >-
  The 2006 authors place no licence on their code and ask only for citation.
  "No licence" is not a permissive licence, and a permissive port does not
  clear the code it derives from. The founder has not decided to clear any
  source. SGP4 is astrodynamics, so it lives in FerroAstro, not
  ferro-fidelity. C2 part a (2026-12-28) pinned Rev 3 of the paper
  (AIAA-2006-6753-Rev3.pdf, SHA-256 3720341442fcda0d22c51c1803700e0921b63872e85f9576772ba28d4ec1d07d)
  and registered its Appendix D and E cases in tests/vectors/sgp4.toml and
  two golden tables; the pages read are listed in
  docs/validation/sgp4-reading-note.md (pages 1, 34-48 read; Appendix F, from
  page 49, not read or used, though a page-locating scan extracted it in
  memory; see the reading note, incident). The numeric WGS-72 constants and the behaviour after
  the last printed row of a decaying case are left to the SGP4 step, from
  the paper's text.
```

### CLK-008 — Fit to a one-day SGP4 arc, with its error budget

```yaml
id: CLK-008
title: "FerroAstro's orbit is fitted to a one-day SGP4 arc, with a stated error budget"
status: draft
criticality: high
verification: test
statement: >-
  ferroastro-clk SHALL fit the six components of the GCRS state at the TLE
  epoch to CLK-007 SGP4 positions, sampled every 60 s over the 24 hours from
  the epoch and rotated TEME to GCRS by the M7 chain. The fit SHALL use
  weighted least squares, with the geocentric force set (Earth monopole,
  J2-J4, Sun and Moon from DE440; no drag). It SHALL report the residual RMS,
  the covariance and the condition estimate. It SHALL state the error budget
  of ADR-0023 section 2: SGP4 error against truth, the fitted
  semi-major-axis error, the drag residual within the arc, the position
  error inside the day, the window-edge error, and the effect on the clock
  and link terms. Results SHALL be given only inside the fitted arc.
acceptance: >-
  For a near-Earth test TLE of Appendix D of AIAA 2006-6753 (registered in
  sgp4.toml), a test runs the fit and checks the fitted state, the residual
  RMS and the condition estimate against values pre-registered in clk.toml.
  A synthetic test fits to positions generated by FerroAstro itself from a
  known state, plus a known periodic perturbation, and recovers the state
  within the pre-registered tolerance. A synthetic test adds a known
  quadratic along-track drift and checks that the reported residual at the
  arc ends equals Delta_s(T)/6 within tolerance. A test fails unless the
  run's error budget lists every item of ADR-0023 section 2 (SGP4 against
  truth, the fitted semi-major-axis error, the drag residual, the
  quadrature position error, the window-edge error, and the clock-rate and
  link-term effects), each with a value and a unit. A request for a time
  outside the arc is refused with a stable FA-E code.
source: >-
  ADR-0023 (Decision Outcome 2, the fit); founder decision X-1 "Fit to an
  SGP4 arc (Recommended)" (2026-12-26).
parent: null
related: [CLK-003, CLK-005, CLK-007, NUM-026]
notes: >-
  The fit uses ferro-fidelity's weighted least squares and variational
  equations through the ADR-0020 adapter, or FerroAstro's own estimator if
  the adapter is not yet built.
```
