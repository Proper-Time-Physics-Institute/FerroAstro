<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# ORK — Orekit port lane (O-lane)

**Scope.** The lane-level rules of the full port of Orekit 14.0 into FerroAstro, decided by
[ADR-0021](../adr/0021-orekit-port.md) (accepted 2026-12-18) and phased in
[OREKIT-PORT-PLAN.md](../strategy/OREKIT-PORT-PLAN.md). The family is one `ORK-xxx` prefix for the
whole lane (ADR-0021 D-8, Q8) and is registered in phase O0 with every status `draft`. These
requirements apply to the port crates only (OREKIT-PORT-PLAN.md §3). They change no existing
requirement, milestone or ladder crate (ADR-0021 §3): ladder crates never depend on port crates and are
never edited from Orekit source, so REF-006 keeps Orekit 13.1.9 as an independent oracle. Per-crate
requirements (one or more per crate, for its corpus) are added by each crate's first PR and take the
next free numbers. *This is engineering guidance, not legal advice.*

---

### ORK-001 — Licence-grant check before a file is ported

```yaml
id: ORK-001
title: "Every Orekit file passes the mechanical licence-grant check, or is listed with its terms, before it is ported"
status: draft
criticality: high
verification: test
statement: >-
  Before a port crate's first port PR, and in every later PR that ports a
  further Orekit file, the licence-grant check of ADR-0021 §8 SHALL be run on
  each Orekit 14.0 Java file the PR ports: (1) the header before `package`
  carries the Apache-2.0 grant; (2) no licence or permission text other than
  the grant appears in the file, or each hit is read by hand and cleared with
  a reason; (3) every file that states it is based on Hipparchus code, or
  carries the Apache Software Foundation header, is read by hand. A file that
  fails (1), or that (2) or (3) flags and the reading does not clear, SHALL be
  listed in the crate's PORTING.md with its terms and SHALL NOT be ported until
  the matching rule of ADR-0021 §8 is applied.
acceptance: >-
  `tools/licence_grant_check.py`, run on the PR's file list against a clone of
  Orekit at tag 14.0 (commit 884e7fd), exits 0 with a decisions file in which
  every flagged file has an outcome (`cleared` with a reason, or `listed`), and
  each `listed` file appears in the crate's PORTING.md with its terms. The
  script's own tests (`tools/tests/test_licence_grant_check.py`) show that each
  of the three checks flags a fixture header and passes a clean one.
source: >-
  ADR-0021 §8 ("Licence-grant check, mechanical"; the three commands and the
  run on all of src/main/java at the 14.0 tag, 2026-12-18); Apache License 2.0
  sections 4 and 6.
parent: null
related: [ORK-002, DEP-009]
notes: >-
  The script reproduces the three shell commands of ADR-0021 §8 in Python, so
  that a crate PR can run them on its own file list and record its decisions.
  The run of 2026-12-18 on all 2 517 main files is ADR-0021's record; it is not
  repeated per crate. The script reads a clone that lives outside every
  repository (ADR-0021 §2); no Orekit file is vendored. Status stays `draft`
  until a maintainer approves it (ORG-011, TST-006).
```

### ORK-002 — Per-file provenance and attribution

```yaml
id: ORK-002
title: "Every Rust file derived from Orekit carries its upstream copyright lines, path and a Modified line"
status: draft
criticality: high
verification: test
statement: >-
  Every Rust file derived from an Orekit 14.0 Java file SHALL carry, in this
  order, one `SPDX-FileCopyrightText` per Copyright line of the Java header
  (verbatim, or the fallback of ADR-0021 §8 when the header has none), the
  `SPDX-FileCopyrightText` of the Proper-Time Physics Institute, the SPDX
  licence expression (`Apache-2.0`, or `Apache-2.0 AND <id>` for a file with
  terms beyond Apache-2.0), the upstream path
  (`src/main/java/org/orekit/<path>.java`) and a "Modified:" line. Each port
  crate SHALL have an attribution test that enforces this for every derived
  file, and its PORTING.md SHALL map each Rust module to its Java file. NOTICE
  SHALL gain the section "Third-party code: Orekit 14.0" in the first PR that
  merges code derived from Orekit, and the Hipparchus-notices section in the
  first PR that merges a file derived from one of the Hipparchus-based Orekit
  files ADR-0021 §8 lists, not before.
acceptance: >-
  Each port crate's attribution test (modelled on
  `crates/ferroastro-erfa/tests/dep009_attribution.rs`) passes in CI and fails
  on a derived file with a missing line; `reuse lint` passes; NOTICE holds the
  sections above from the PRs named, and no earlier.
source: >-
  ADR-0021 §8 ("Per-file provenance", "Attribution test", "NOTICE", "Rule for
  ported files with terms beyond Apache-2.0", "REUSE"); Apache License 2.0
  sections 4(b), 4(c), 4(d).
parent: null
related: [ORK-001, DEP-009]
notes: >-
  The attribution-test template landed in O0 (OREKIT-PORT-PLAN.md) before any
  port crate exists, in `ferroastro_testdata::ork_attribution`. A crate is a
  port crate when its PORTING.md or PARITY-CONTRACT.md names Orekit (any
  case); it must hold at least one derived file and `tests/ork002_attribution.rs`
  (the module's `PORT_CRATE_TEST_TEMPLATE`), and derived code outside a port
  crate is an error. Every `.rs` file under each crate in `crates/` is
  scanned, except the crate's own `target/`. Every comment is read (leading,
  trailing, doc and block-comment lines; string and character literals are
  skipped). A file counts as derived when a comment names `org/orekit` or
  `org.orekit`, names Orekit with a porting phrase ("port of", "ported",
  "translation of", "translated", "derived from", "adapted from", "copied
  from", "transcribed"), or, in a port crate, carries an upstream
  `SPDX-FileCopyrightText` line. This is a heuristic: a derived file that
  names neither its source nor Orekit in any comment is not detected outside
  a port crate, and inside one the crate fails unless some file is derived.
  Files other than `.rs` (for example `include!`d fragments) and Rust files
  outside `crates/` are not scanned. Header lines inside a fenced doc block do
  not count, and an unclosed fence is an error. The checks cover the header
  (in the leading comment block, in order, exactly one Port, licence,
  institute and Modified line each, a dated institute line, a non-empty
  Modified line, licence `Apache-2.0`, `Apache-2.0 AND MIT` or `Apache-2.0
  AND LicenseRef-*`), the duties of the files ADR-0021 §8 names (the eight
  ASF-header files, OceanLoading, Laas2015, the Hipparchus-based files on a
  `//! Hipparchus:` line), the PORTING.md row (Rust file, full upstream path,
  "modified"), the LICENSES texts, and NOTICE: each section exactly when due,
  with its tag and commit, the text §8 quotes verbatim ("2002-2026 CS GROUP";
  "Hipparchus, Copyright 2016-2021 The Hipparchus project"), the holders and
  years §8 paraphrases, the derived crates or files, and no Ulf Adams notice.
  Orekit's NOTICE.txt itself is not checked verbatim: §8 does not quote it,
  and the lane reads no Orekit file outside a port PR. Fixture unit tests
  reproduce each finding of the refuting check and of the #104 review.
  `crates/ferroastro-testdata/tests/ork002_workspace.rs` runs the workspace
  check now and asserts that it scanned the workspace and did not class
  `ferroastro-erfa` as an Orekit port crate; until a port crate exists it
  finds no derived file and checks that NOTICE carries neither section.
  Copyright lines are copied verbatim, never normalised; that cannot be
  checked without the Orekit source.
```

### ORK-003 — A parity contract per port crate before its first Rust code

```yaml
id: ORK-003
title: "Each port crate merges PARITY-CONTRACT.md and its pre-registered tolerance vectors before its first Rust code"
status: draft
criticality: high
verification: inspection
statement: >-
  Each port crate SHALL have a PARITY-CONTRACT.md, merged before the crate's
  first Rust code, with the four parts of ADR-0021 §5: the unit of parity (a
  public Rust item against the corresponding Orekit call on a recorded input);
  the closed list of acceptable differences; the unacceptable differences
  (error kind, input domain, ordering, counts and discrete results, which match
  exactly); and the measurement (named corpus, denominator, maximum difference
  per quantity). Each compared quantity SHALL have one tolerance class (exact,
  ULP-bounded, or an absolute or relative band) registered as a vector with
  provenance (ADR-0004) before the port code it bounds. Triage outcomes (2) and
  (3) of ADR-0021 §5 SHALL be decisions of the contract owner, recorded in the
  contract with a date and a reason.
acceptance: >-
  For every port crate, `git log` shows PARITY-CONTRACT.md and its tolerance
  vectors merged in a PR earlier than the first PR adding a `.rs` file under the
  crate's `src/`; the contract has the four parts; every corpus test cites an
  ORK requirement (`trace.py --check`); each tolerance change is a
  `golden-change` PR with provenance.
source: >-
  ADR-0021 §4 (phase 2, "Characterize") and §5; rewrite-rs/skills
  port-to-rust PARITY-CONTRACT.md at 3401e96; ADR-0004.
parent: null
related: [ORK-004, TST-002, TST-003]
notes: >-
  The house pattern is crates/ferroastro-erfa/PARITY-CONTRACT.md. Where a port
  crate wraps an existing FerroAstro crate (ADR-0021 §6, reuse rule), the
  contract records the FerroAstro-against-Orekit tolerance. Where a quantity runs
  through ferro-fidelity's clean-room numerics, it is in the band class, with
  the band measured on a pilot run (ADR-0021 §5).
```

### ORK-004 — Reproducible Orekit 14 parity oracle

```yaml
id: ORK-004
title: "Port corpora come from a separate, pinned Orekit 14 image and regenerate byte-identically"
status: draft
criticality: high
verification: test
statement: >-
  Every recorded corpus a port crate is checked against SHALL be generated in
  the port oracle image `ci/oracles/orekit14`, separate from the REF-006 image,
  built with the base image by digest, the JDK at an exact version, the Orekit
  14.0 and Hipparchus 5.0 jars by URL and SHA-256, and data by pinned commit and
  tree digest, with no FerroAstro build inside. The runner SHALL use Orekit's
  documented API only and exchange plain files. Every output SHALL carry a
  provenance header (tool, Orekit and Hipparchus versions, runner commit, image
  digest, input-file SHA-256), and its data rows SHALL be pinned by SHA-256 in
  the vectors that use them. Regenerating a corpus in the image SHALL reproduce
  its data rows byte for byte.
acceptance: >-
  The image builds twice from the same Dockerfile and yields the same output
  digests for the smoke family; the manual `oracles` workflow's
  `oracle: orekit14` entry regenerates each committed corpus and its `check`
  job finds the data rows byte-identical; `ci/oracles/orekit` stays at Orekit
  13.1.9 / Hipparchus 4.0.3.
source: >-
  ADR-0021 §5 ("Oracle"), D-8 and Q5; OREKIT-PORT-PLAN.md O0; ADR-0009;
  CI-001, CI-003.
parent: null
related: [ORK-003, CI-001, CI-003, CI-004, LIC-005, REF-006]
notes: >-
  For a port crate the image is a parity oracle: it shows the port reproduces
  Orekit, not that Orekit is right; physical correctness keeps coming from
  FerroAstro's independent oracles (ADR-0021 §5, "Independence"). A re-pin to a
  later Orekit release is a deliberate PR that regenerates every corpus and
  records each changed output (ADR-0021 §2). The image holds no data: the
  smoke family reads the pinned USNO leap-second and EOP files, mounted
  read-only. Its corpus is ci/corpus/orekit14/orekit14-smoke.csv, data rows
  pinned by SHA-256 in tools/tests/test_orekit14_smoke.py (an O0 choice:
  the pin is a Python constant, not a tests/vectors row, so the ratchet does
  not watch it; port-crate corpora are pinned in their vectors); two runs and a
  --no-cache rebuild gave byte-identical data rows (2026-12-24). The corpus is
  regenerated by tools/oracles/run_oracles.sh orekit14, which writes the
  CI-003 MANIFEST.json on the host from each output's header
  (tools/oracles/orekit14_manifest.py); the manual oracles workflow's
  oracle: orekit14 entry runs it and its check job compares the data rows with
  ci/corpus/orekit14 (oracles.compare_goldens, text lines without the header).
  The USNO inputs are dated snapshots, so the oracle: orekit14 dispatch is
  opt-in (never in all) and works only while USNO serves the pinned bytes.
  Founder decision, 2026-12-24: asked what counts as O0's exit evidence, the
  founder answered "Local host run (Recommended)": the recorded local run on the
  host with the pinned USNO copies is the exit evidence, and the GitHub oracle:
  orekit14 dispatch stays opt-in (not in the default all) and is used while USNO
  serves the pinned bytes. O0's exit evidence is the run of
  tools/oracles/run_oracles.sh orekit14 on the host that keeps the pinned USNO
  copies (PTPI/fa-data), at commit afffc4c66e867724d721665e0771ed0914a3903a,
  image sha256:ee8137ffa5bd5470152a51fed30b327bf567b2b63268d4ee11a8c5e8a13c1609,
  run twice on 2026-12-25 with identical results: data-row SHA-256
  87c773648e23da94b4b46f67ee2c4618325c981f2d6cbf69bd88d9a0857d279c, the same as
  the committed corpus (compare_goldens: IDENTICAL), with valid CI-003
  manifests.
```

### ORK-005 — Data-family gate

```yaml
id: ORK-005
title: "No Orekit-lane data family is fetched or committed before its founder approval is recorded"
status: draft
criticality: high
verification: inspection
statement: >-
  A data family used by the port lane (orekit-data contents, external data
  products, and the files of Orekit's jar resources) SHALL NOT be fetched,
  mirrored or committed until its row in OREKIT-PORT-PLAN.md §7 records the
  publisher's terms (with links and the date read) and the founder's decision
  "approved" (or, for CelesTrak space weather, "allowed", with at most one
  cached fetch per CI run). An approved family SHALL be fetched from its primary
  publisher and pinned by SHA-256 (tests/data/MANIFEST.toml), never vendored or
  mirrored from orekit-data; a file SHALL be committed only where the approved
  terms allow redistribution and its holder and licence are in REUSE.toml. A
  model whose family is excluded or undecided SHALL NOT be ported, including on
  synthetic inputs alone, until the family is approved.
acceptance: >-
  For every data product a port crate or the orekit14 image uses, the plan's §7
  row says "approved" (or "allowed") with the founder's date; the product has a
  SHA-256 pin from its primary publisher; no file of an excluded family
  (JB2008, the FES grids, DTM2000, the ITU-R P.834 text, NeQuick on
  2026-12-18) or of the undecided Love-number file is fetched or committed.
source: >-
  ADR-0021 §9 and D-7 (Q10); OREKIT-PORT-PLAN.md §7; founder decisions of
  2026-12-18 recorded in FerroAstro PR #93 comment 7857432425.
parent: null
related: [DEP-017, LIC-003]
notes: >-
  Approval covers use in CI; committing a file needs terms that allow
  redistribution. Credentialed sources are fetched only with a CI secret that
  is never printed (ADR-0021 §9).
  Founder decision 2026-12-24, question "may the smoke test use the IERS 2010
  tables inside the pinned Orekit jar?", answer "Allow in the oracle
  (Recommended)": in-jar use of Orekit's own data tables is allowed inside the
  orekit14 oracle image only, pinned through the jar's SHA-256 and cited;
  anything the Rust port uses fetches the tables from their publisher and pins
  them by SHA-256 (O3). The committed smoke corpus
  (ci/corpus/orekit14/orekit14-smoke.csv) repeats a few values derived from the
  pinned USNO files (UTC-TAI, UT1-UTC, pole and nutation corrections at one
  date) inside Orekit's outputs; USNO states no terms and the files are treated
  as US government work, so these derived values may be committed, while the
  USNO files themselves stay download-only.
```

### ORK-006 — Lane-wide name-mapping index

```yaml
id: ORK-006
title: "Every ported Orekit class and public method appears in its crate's PORTING.md and the lane-wide name-mapping index"
status: draft
criticality: low
verification: inspection
statement: >-
  Each port crate's PORTING.md SHALL map every ported Orekit class and public
  method to its Rust item (crate and module), and the lane-wide index
  docs/strategy/OREKIT-NAME-MAP.md SHALL collect those rows, so that Orekit
  users can find the Rust item for an Orekit name. A PR that adds, renames or removes a
  row in a crate's PORTING.md SHALL make the same change in the index.
acceptance: >-
  For every port crate, the rows of its PORTING.md name-mapping table and its
  rows in OREKIT-NAME-MAP.md are the same set; every Rust item named there
  exists in the crate's public API.
source: >-
  ADR-0021 §10 ("Names", D-6, Q6); OREKIT-PORT-PLAN.md O0.
parent: null
related: [ORK-002]
notes: >-
  Names follow Rust conventions (ADR-0021 §10); the index exists only to keep
  Orekit users oriented. A Field twin collapsed into one generic item maps both
  Orekit names to the same Rust item.
```

### ORK-007 — `ferroastro-refsys` time parity (O2)

```yaml
id: ORK-007
title: "ferroastro-refsys reproduces Orekit 14.0's TimeOffset, DateComponents and Month on the orekit14 corpora"
status: draft
criticality: high
verification: test
statement: >-
  Every public item of ferroastro-refsys ported in phase O2 SHALL reproduce, on
  every row of its orekit14 corpus family, the output of the corresponding
  Orekit 14.0 call: exactly for integer, discrete, parsed and formatted outputs
  (TimeOffset seconds and attoseconds, calendar fields, J2000 days, week numbers,
  enum values, strings) and for every result that is an error, whose kind SHALL
  match; and within the registered tolerance class for every other quantity.
  Each family's data rows SHALL be pinned by SHA-256 in the vectors that use
  them, together with their row count.
acceptance: >-
  For the families time-offset and date-components
  (ci/corpus/orekit14/orekit14-<family>.csv), the corpus test reads every row,
  calls the Rust item, and counts mismatches; the count equals the registered
  value 0 (ORK-REFSYS-*-MISMATCHES), the row count equals its vector, and the
  data rows hash to the SHA-256 recorded in that vector. Rows of an accepted
  divergence recorded in the parity contract's Triage
  (crates/ferroastro-refsys/PARITY-CONTRACT.md, moved there from
  docs/strategy/orekit/refsys/ with the crate's first code) give the
  port's documented result instead, and their count equals its registered
  value (ORK-REFSYS-*-DIVERGENCES). A row whose operation the test does not
  know fails the test.
source: >-
  ADR-0021 §4 (phases 2 and 3), §5 (tolerance classes: TimeOffset integer parts
  and calendar fields are exact); OREKIT-PORT-PLAN.md O2; founder decision
  2026-12-26 ("Start no-interp parts (Recommended)").
parent: ORK-003
related: [ORK-004, ORK-009]
notes: >-
  First O2 unit: TimeOffset, DateComponents and Month (no ferro-fidelity
  dependency). Later O2 units (TimeComponents, DateTimeComponents, the time
  scales without EOP, the leap-second loaders) add their families to this
  requirement. The corpora are generated by the RefsysTime.java families of the
  orekit14 runner from a fixed input list and draws from java.util.Random with
  a fixed seed; no data file is read.
  Founder decision, 2026-12-26, on non-ASCII Unicode digits in TimeOffset.parse
  and Month.parseMonth, answer quoted: "Reject, record divergence
  (Recommended)". The port keeps ASCII-only parsing; the corpus pins Orekit's
  behaviour on those inputs and the divergence counts are registered.
  The from_j2000_day sweep (crates/ferroastro-refsys/tests/date_components_sweep.rs)
  also cites this requirement: it is a property check, not a corpus comparison,
  showing that DateComponents::from_j2000_day and the calls on its result never
  return IndexOutOfBounds for any i32 offset (a sample in the PR tier, every
  offset in the nightly tier). It backs the "Unreachable variants" record in the
  crate's PORTING.md.
```

### ORK-008 — `ferroastro-refsys` EOP and frames parity (O3)

```yaml
id: ORK-008
title: "ferroastro-refsys reproduces Orekit 14.0's EOP, IERS-convention and frame transforms on the orekit14 corpora"
status: draft
criticality: high
verification: test
statement: >-
  Every public item of ferroastro-refsys ported in phase O3 SHALL agree with
  the orekit14 corpus families eop, time-scales-eop, frames-iers,
  frames-equinox, frames-lof and transforms-rates within its registered
  tolerance class, and the CIO chain SHALL agree with M7's pyerfa evidence
  within the registered band. Every IERS-convention table the port reads SHALL
  be fetched from its publisher and pinned by SHA-256 (ORK-005).
acceptance: >-
  Each family's corpus test reports zero mismatches against its registered
  vectors; the M7 cross-check vector holds; no IERS table is read from the
  Orekit jar outside the oracle image.
source: >-
  ADR-0021 §5, §9; OREKIT-PORT-PLAN.md O3; founder decisions 2026-12-24 ("Allow
  in the oracle (Recommended)", in-jar tables in the oracle image only) and
  2026-12-26 ("Position/velocity first (Recommended)").
parent: ORK-003
related: [ORK-004, ORK-005, ORK-009]
notes: >-
  Registered with the crate's first PR so that O3's PRs cite it; no test cites
  it until O3 starts. Position and velocity land first; acceleration and
  angular acceleration follow the ferro-fidelity ADR-0013 higher-order dual
  amendment. The Lagrange, CR3BP and two-body barycentric frames moved to O4
  (founder decision 2026-12-26).
```

### ORK-009 — ferro-fidelity pins before port code

```yaml
id: ORK-009
title: "A port module that needs ferro-fidelity numerics lands only after that piece is released at a pinned commit"
status: draft
criticality: medium
verification: inspection
statement: >-
  A ferroastro-refsys module that uses interpolation, rotations or dual numbers
  SHALL land only after the ferro-fidelity step it needs (13, interpolation;
  14, vectors and rotations; 11 or the ADR-0013 higher-order amendment, duals)
  is released at a ferro-fidelity commit that FerroAstro pins (ADR-0017), and
  its PR SHALL name that pin.
acceptance: >-
  Every ferroastro-refsys PR that adds a dependency on a ferro-fidelity crate
  names the pinned commit in its description and in PORTING.md.
source: >-
  ADR-0021 §7 and D-5; OREKIT-PORT-PLAN.md O1 and O2.
parent: null
related: [ORK-007, ORK-008]
notes: >-
  The first O2 unit (TimeOffset, DateComponents, Month) needs no ferro-fidelity
  piece.
```
