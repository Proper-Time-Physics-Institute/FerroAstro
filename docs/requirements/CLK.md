<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# CLK — ISS clock-comparison viewer

**Scope.** The proper-time comparison between a clock on the ISS and a ground clock over a laser link (ACES/ELT), together with its 3D viewer. The program is decided by [ADR-0023](../adr/0023-iss-clock-comparison-viewer.md) (proposed 2026-12-25; founder decisions V-1…V-4 of 2026-12-25 and V-5…V-9 of 2026-12-26). It sits outside the Mercury ladder: no ladder milestone waits on it, and these requirements change no existing requirement. Every status starts as `draft`. Expected values are pre-registered with provenance before the code they test (ADR-0004, ADR-0015).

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
    and the tropospheric asymmetry;
  - their sum.
  Each term SHALL carry a stated accuracy, the larger of its model truncation
  and its propagated input error, and the vector ID of its pre-registered
  check.
acceptance: >-
  A test checks that the terms sum to the total within the rounding bound.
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

### CLK-003 — ISS orbit from a pinned initial state, with an age budget

```yaml
id: CLK-003
title: "The ISS orbit is propagated by FerroAstro from a pinned, dated TLE converted at its epoch"
status: draft
criticality: high
verification: test
statement: >-
  The ISS orbit SHALL be propagated with FerroAstro's integrators and a
  geocentric force set (Earth monopole, J2-J4, Sun and Moon from DE440; no
  drag in the first release). Its initial state SHALL be the TEME state of a
  TLE evaluated by the CLK-007 SGP4 at the TLE epoch and rotated to GCRS by
  the M7 chain. The TLE file SHALL be pinned by SHA-256 under
  tests/data/MANIFEST.toml, signed off by the founder, and never committed
  unless its source's terms allow it. The output SHALL include the TLE epoch,
  the propagation age and an orbit error budget that grows with that age,
  and the page SHALL re-initialise from a fresh TLE once the TLE is older
  than 24 hours, labelling any older state. TLEs SHALL come from CelesTrak,
  download-only.
acceptance: >-
  A test checks the TLE-to-GCRS initial state against a pre-registered
  reference within its stated error. A test compares the drag-free
  propagation with the SGP4 orbit of the same TLE over the age limit, within
  the pre-registered age budget. A test refuses an unpinned or
  hash-mismatched TLE with a stable FA-E code.
source: >-
  ADR-0023 (Decision Outcome 2); founder decisions V-2 (2026-12-25), V-5
  "TLE at epoch", V-7 "Full model later", W-1 "CelesTrak, download-only
  (Recommended)" and W-2 "24 h (Recommended)" (2026-12-26).
parent: null
related: [CLK-002, CLK-005, CLK-007, DEP-017]
notes: >-
  A full atmosphere model is a later step with its own ADR. Space-Track
  is not used.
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
  in the link exactly when the ISS is above its mask, the station is inside
  the cone, and the line of sight is clear of the Earth. The pass and link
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
  is used. The error of the chain SHALL be stated, from M7's registered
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
  TEME is defined as in Vallado et al. 2006 (AIAA 2006-6753), through the
  equation of the equinoxes.
```

### CLK-006 — Viewer ABI, labels and provenance

```yaml
id: CLK-006
title: "The clock viewer is a no-import wasm module whose page shows only engine outputs, labelled"
status: draft
criticality: medium
verification: test
statement: >-
  The CLK engine SHALL build for wasm32-unknown-unknown with no imports and a
  documented extern "C" ABI prefixed fcv_. The page SHALL show only engine
  outputs: the ISS track, stations, cone, link windows and the per-term clock
  curves with their accuracy bands. It SHALL label any assumption, and SHALL
  give each curve's requirement and vector ID. No maintainer estimate SHALL be
  shown as a result.
acceptance: >-
  A test checks that the wasm module has an empty import section and that
  every exported symbol is in the ABI table. The native build's digest of a
  fixed scenario equals the wasm build's digest. The page is checked by
  inspection against the digest outputs.
source: >-
  ADR-0023 (Decision Outcome 4); founder decision V-1 (2026-12-25);
  docs/viewer/DESIGN.md (ABI pattern of API-004).
parent: null
related: [CLK-002, API-004]
notes: >-
  The globe is three.js (MIT), pinned from cdnjs (founder decision V-8,
  2026-12-26).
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
  licence has not been checked and found permissive. It SHALL output TEME
  position and velocity, and SHALL report the published error conditions
  as typed errors with stable FA-E codes.
acceptance: >-
  The near-Earth verification cases published with AIAA 2006-6753 are
  registered in tests/vectors/sgp4.toml before any SGP4 code, read as data
  from the published results. The implementation reproduces each case's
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
