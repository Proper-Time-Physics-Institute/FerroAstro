<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# CLK — ISS clock-comparison viewer

**Scope.** The proper-time comparison between a clock on the ISS and a ground clock over a laser link (ACES/ELT), together with its 3D viewer. The program is decided by [ADR-0023](../adr/0023-iss-clock-comparison-viewer.md) (proposed 2026-12-25; founder decisions V-1…V-4 of 2026-12-25; V-5…V-9 open). It sits outside the Mercury ladder: no ladder milestone waits on it, and these requirements change no existing requirement. Every status starts as `draft`. Expected values are pre-registered with provenance before the code they test (ADR-0004, ADR-0015).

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
title: "The ISS orbit is propagated by FerroAstro from a pinned, dated initial state"
status: draft
criticality: high
verification: test
statement: >-
  The ISS orbit SHALL be propagated with FerroAstro's integrators and a
  geocentric force set (Earth monopole, J2-J4, Sun and Moon from DE440, and
  drag if decided). It SHALL start from an initial state whose source file is
  pinned by SHA-256 under tests/data/MANIFEST.toml and signed off by the
  founder. The output SHALL include the state's epoch, the propagation age
  and an orbit error budget that grows with that age.
acceptance: >-
  A test propagates from the pinned state and compares later samples of the
  same source with the propagated orbit, within the pre-registered error
  budget for that age. A test refuses an unpinned or hash-mismatched source
  with a stable FA-E code.
source: >-
  ADR-0023 (Decision Outcome 2); founder decision V-2 (2026-12-25); V-5 and
  V-7 open.
parent: null
related: [CLK-002, DEP-017]
notes: >-
  The candidate source is NASA's ISS trajectory OEM, licence us-pd, which
  decision V-5 settles.
```

### CLK-004 — Stations, detector cone and link windows

```yaml
id: CLK-004
title: "Link windows follow from cited station coordinates, elevation masks and the detector cone"
status: draft
criticality: medium
verification: test
statement: >-
  Station coordinates SHALL come from a pinned public source (ILRS site logs
  or ITRF2020 SLR solutions) whose terms have been checked. The detector cone
  half-angle and the elevation masks SHALL each be cited. A station SHALL be
  in the link exactly when the ISS is above its mask, the station is inside
  the cone, and the line of sight is clear of the Earth. The pass and link
  window edges SHALL be located by root finding with a stated time
  tolerance.
acceptance: >-
  On synthetic overhead and low-elevation passes, the window edges match
  independently computed geometry within the stated tolerance. A station
  just outside the cone or below the mask is excluded.
source: >-
  ADR-0023 (Decision Outcome 3); founder decision V-4 (2026-12-25); ELT
  papers cited in ADR-0023.
parent: null
related: [CLK-003, CLK-005]
notes: >-
  Until a mask value is cited, the viewer may show a labelled assumption and
  never an unlabelled number.
```

### CLK-005 — Earth orientation chain with a stated error

```yaml
id: CLK-005
title: "The GCRS-ITRS chain used by CLK states its error"
status: draft
criticality: medium
verification: test
statement: >-
  The rotation between GCRS and ITRS used by CLK SHALL be either the M7 chain
  (ADR-0018, PHY-024 to PHY-027) or the interim chain decided in V-6. Its
  error against the full IAU 2006/2000A chain SHALL be stated, as an angle
  and as its effect on station position, on link window times and on each
  link term.
acceptance: >-
  For the interim chain, a test bounds its difference from a pre-registered
  full-chain reference (pyerfa values, as in M7's vectors) over the
  viewer's span by the stated error. When M7 lands, CLK switches to it and
  this test reads the M7 bound.
source: >-
  ADR-0023 (what exists, V-6); ADR-0018.
parent: null
related: [CLK-004, PHY-024, PHY-025, PHY-026, PHY-027]
notes: >-
  The recommended interim chain is pmat06 plus the Earth rotation angle from
  the pinned UT1, which leaves out nutation (up to about 17 arcsec) and polar
  motion.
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
  The globe library is decided in V-8.
```
