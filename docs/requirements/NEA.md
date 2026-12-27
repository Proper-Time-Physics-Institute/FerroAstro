<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# NEA — Relativistic near-Earth-asteroid benchmark

**Scope.** The relativistic NEA benchmark on Minor Planet Center (MPC) and Rubin data, decided by
[ADR-0022](../adr/0022-relativistic-nea-benchmark.md) (proposed 2026-12-21; founder decisions
D-1…D-7 of 2026-12-21) and planned in
[NEA-BENCHMARK-PLAN.md](../strategy/NEA-BENCHMARK-PLAN.md). The program is outside the Mercury
ladder: no ladder milestone waits on it, and these requirements change no existing requirement.
Every status starts `draft`. Expected values are pre-registered with provenance before the code
they test (ADR-0004, ADR-0015).

---

### NEA-001 — Pre-registered object selection

```yaml
id: NEA-001
title: "The benchmark's asteroids are chosen by a rule registered before any fit"
status: draft
criticality: high
verification: test
statement: >-
  The set of asteroids fitted by the benchmark SHALL be fixed by a selection
  rule and a designation list in a vector file under tests/vectors/, with the
  SBDB values the rule reads and their retrieval date, merged before any fit
  of the benchmark is run. The rule SHALL state its thresholds on perihelion
  distance, eccentricity, observation arc, observation count, the presence of
  X05 observations (for ranking) and the availability of a published A2.
acceptance: >-
  A test reads the vector file, re-applies the rule to the recorded SBDB values
  and obtains exactly the registered designation list; the file's merge commit
  precedes the first commit that adds a fit result (checked by inspection of
  the history in the fitting PR).
source: >-
  ADR-0022 (Object selection); NEA-BENCHMARK-PLAN.md §3; JPL Small-Body
  Database (values pinned per NEA-002).
parent: null
related: [NEA-002, NEA-004]
notes: >-
  Proposed thresholds (ADR-0022): q < 0.35 au, e > 0.6, arc >= 20 years,
  >= 200 optical observations, numbered, an SBDB A2. The exact thresholds are
  fixed in the vector file, not here. Using X05 presence for ranking is a
  maintainer design choice, not a founder decision.
```

### NEA-002 — MPC data download-only, pinned and credited

```yaml
id: NEA-002
title: "MPC data are fetched by checksum pin, never committed or redistributed, only results are published, and the MPC is credited"
status: draft
criticality: high
verification: test
statement: >-
  Every data product the benchmark reads from the MPC (observations, the
  observatory-code table, the X05 dump) and from JPL (SBDB, the debiasing table) SHALL
  be a dated snapshot listed in tests/data/MANIFEST.toml with its URL, file
  name, size, SHA-256 and retrieval date, fetched on demand and verified
  against that pin. No such file, and no catalogue derived from MPC data,
  SHALL be committed to the repository or redistributed in any form. Outputs
  derived from MPC data MAY be published only as fitted parameters, their
  uncertainties and covariances, residual statistics and digests; the
  observations, and per-observation residual tables or any output from which
  the observations can be reconstructed, SHALL NOT be published. Every
  report, published output and data-loading module that uses MPC data SHALL
  credit "the IAU Minor Planet Center".
acceptance: >-
  The fetch tool refuses a file whose SHA-256 differs from its pin (a test with
  a corrupted fixture); a repository check finds no MPC-derived data file under
  version control; a test checks that the data-loading module's documentation
  and the report template contain the credit line; a test checks that the
  benchmark's published outputs (report tables, vector rows) carry no
  per-observation time, position or residual column.
source: >-
  ADR-0022 D-3 (founder decision 2026-12-21, NEA-Q2: download-only, checksum
  pins, never commit or redistribute, credit the IAU Minor Planet Center) and
  D-7 (founder decision 2026-12-21, "Results yes, data no"); MPC
  FAQ (database "freely available to the public"; no licence published,
  NEA-BENCHMARK-PLAN.md §4).
parent: null
related: [REF-001, LIC-003, DEP-017, ORG-011]
notes: >-
  Each MANIFEST entry needs the founder's sign-off: the MANIFEST is part of
  the human-owned meta surface (ORG-011) and agent-taken pins await human
  confirmation (REF-001 notes). LIC-003 is authoritative for not committing
  data files, DEP-017 for released artifacts; this requirement adds the
  no-redistribution and credit rules of D-3 for MPC data. JPL and ESA terms
  are checked per product before its entry is signed off. B1 (2026-12-24):
  first pin `mpc-obscodes`, signed off by the founder 2026-12-23; then the
  debiasing table `jpl-debias-2018` and the 26 `mpc-obs-<designation>`
  observation snapshots, signed off by the founder 2026-12-24; citing tests in
  tools/tests/test_fetch_jpl.py (snapshot products with a JSON body, no MPC
  file tracked, observation pins match the approved list, debias archive not
  tracked).
```

### NEA-003 — Three dynamical models, each with A2

```yaml
id: NEA-003
title: "Each object is fitted in the Newtonian, 1PN and 1PN + solar J2 models, each with the Yarkovsky A2"
status: draft
criticality: high
verification: test
statement: >-
  The benchmark SHALL fit each selected object's orbit to MPC optical
  astrometry in three dynamical models: Newtonian; 1PN with PPN beta = gamma =
  1 and solar Lense-Thirring; and 1PN plus the solar quadrupole J2. Every model
  SHALL also fit the Yarkovsky transverse parameter A2, and SHALL declare its
  gauge and frame (AGENTS.md rule 4). Radar observations SHALL NOT be used.
acceptance: >-
  For each object and model the fit output records the model name, its gauge,
  the fitted elements, A2 and their covariance, the chi-squared and the number
  of observations kept; a test checks that the three models differ only in the
  force terms named above.
source: >-
  ADR-0022 (Goal and scope; D-5, founder decision 2026-12-21: optical only,
  radar later); Verma, Margot & Greenberg 2017 (arXiv:1707.08675); Hees et al.
  2015 (arXiv:1509.06868; omitting solar Lense-Thirring biases beta and J2).
parent: null
related: [NEA-004, NEA-005]
notes: >-
  The joint beta-J2 fit (ADR-0022 goal 3) is pipeline validation, reported in
  the technical report (D-6); it has no acceptance band here.
```

### NEA-004 — Validation against SBDB

```yaml
id: NEA-004
title: "Fitted orbits and A2 agree with JPL SBDB within k sigma, k fixed before fitting"
status: draft
criticality: high
verification: test
statement: >-
  For each selected object, the 1PN fit's elements and A2 SHALL agree with the
  published JPL SBDB solution within k times the published 1-sigma
  uncertainty, with k fixed in a vector row registered before any fit.
acceptance: >-
  Vector rows hold, per object, the SBDB elements, A2 and their sigmas (with
  retrieval dates), and the factor k; a test compares the fit
  output with them and fails on any excess. The Newtonian-1PN chi-squared
  difference and the shift in the perihelion rate are reported against the
  analytic 1PN advance within a band registered with the rows.
source: >-
  ADR-0022 (Validation; Evidence plan); JPL SBDB (pinned per NEA-002).
parent: null
related: [NEA-001, NEA-002, NEA-003]
notes: >-
  The published solutions use their own data selection, weighting and force
  models, so k allows for those differences; it is a validation band, not a
  claim of identity. Validation is against SBDB only (founder decision
  2026-12-24, "SBDB only (Recommended)"): ESA's general terms allow personal
  non-commercial use only and require prior written authorisation to publish
  or derive from NEOCC content, so no NEOCC values are used or published. This
  edit changes a SHALL, so the ratchet's approval finding applies.
```

### NEA-005 — X05 reported separately

```yaml
id: NEA-005
title: "Results are reported with and without the Rubin (X05) observations"
status: draft
criticality: medium
verification: test
statement: >-
  The benchmark SHALL use the optical observations of every observatory, and
  SHALL report every fit both with and without the observations of
  observatory code X05, together with the X05 residual statistics and the
  fitted X05 error-inflation factor separately (statistics only, never
  per-observation residuals, NEA-002).
acceptance: >-
  The fit output for each object contains both variants and an X05 residual
  summary (counts, mean, RMS, chi-squared); a test checks that the variant without X05 uses no observation
  whose station code is X05 and that the counts add up.
source: >-
  ADR-0022 D-4 (founder decision 2026-12-21, NEA-Q3: all observatories, X05
  reported separately); SITCOMTN-180 (Rubin positional uncertainties
  underestimated).
parent: null
related: [NEA-003]
notes: >-
  The inflation factor for X05 is fitted and registered with its derivation
  (NEA-BENCHMARK-PLAN.md §8).
```

### NEA-006 — Observation-model evidence and a reproducibility digest

```yaml
id: NEA-006
title: "The observation model is checked against independent oracles, and fit outputs are digested"
status: draft
criticality: medium
verification: test
statement: >-
  The light-time, stellar-aberration, gravitational-deflection and
  topocentric-position computations SHALL each be checked against
  pre-registered rows from an independent oracle (pyerfa, JPL Horizons, or a
  closed form), and the end-to-end predicted astrometric positions against JPL
  Horizons at pinned epochs, each within a stated bound in mas. The benchmark
  SHALL pin a SHA-256 digest of each object's fit outputs (a digest may be
  published, NEA-002).
acceptance: >-
  Each computation's test loads its rows by id and meets its bound; the
  end-to-end test meets its registered band on the pilot set; the digest test
  reproduces the pinned digests in debug and release builds.
source: >-
  ADR-0022 (Evidence plan); ERFA via pyerfa 2.0.1.5 (`ab`, `ld`, `ldsun`);
  JPL Horizons.
parent: null
related: [NEA-002, NEA-003]
notes: >-
  Orekit is not an oracle for these rows unless the port lane reaches O10
  (REF-006 keeps ladder crates free of Orekit-derived code).
```
