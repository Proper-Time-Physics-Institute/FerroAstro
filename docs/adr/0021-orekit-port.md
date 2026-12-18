---
status: proposed
date: 2026-12-18
decision-makers: founder (D-1 to D-4, 2026-12-18, questionnaire); founder sign-off pending on the rest and on the open questions listed below
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# A full port of Orekit into FerroAstro, as a parallel lane

Related: [ADR-0001](0001-units-frames-time-scales-as-newtypes.md) (typed frames), [ADR-0002](0002-real-scalar-and-precision-modes.md) and [ADR-0017](0017-real-scalar-moves-to-ferro-fidelity.md) (`Real` in ferro-fidelity), [ADR-0003](0003-time-scales-hifitime-plus-erfa-port.md), [ADR-0004](0004-test-vector-provenance-format.md) (vector provenance), [ADR-0009](0009-reference-oracles-and-gpl-isolation.md) (oracles, data pins), [ADR-0015](0015-evidence-gated-merges.md) (evidence-gated merges, ratchet), [ADR-0018](0018-earth-orientation-in-ferroastro-erfa.md) (M7 Earth orientation), [ADR-0020](0020-ferroastro-use-of-ferro-fidelity-ode-layer-and-stm.md) (ferro-fidelity ODE layer, STM); ferro-fidelity ADR-0001 (charter and layering, as amended 2026-12-13), ADR-0004 (clean room), ADR-0011, ADR-0012, ADR-0013; [MISSION.md](../strategy/MISSION.md), [COVERAGE-MAP.md](../strategy/COVERAGE-MAP.md), [ROADMAP.md](../strategy/ROADMAP.md); the house port pattern [`crates/ferroastro-erfa/PORTING.md`](../../crates/ferroastro-erfa/PORTING.md) and [`PARITY-CONTRACT.md`](../../crates/ferroastro-erfa/PARITY-CONTRACT.md); REF-006, DEP-008, DEP-017, LIC-001…005, API-002. Phased plan: [OREKIT-PORT-PLAN.md](../strategy/OREKIT-PORT-PLAN.md).

## Context and Problem Statement
MISSION.md says FerroAstro rebuilds the Fortran and Java foundations of astrodynamics, and names Orekit. Until now that was meant as **clean-room** reimplementation: COVERAGE-MAP.md said that neither FerroAstro nor ferro-fidelity ports Orekit, and Orekit 13.1.9 with Hipparchus 4.0.3 runs only as a file-exchanging oracle (REF-006, `ci/oracles/orekit`). The one port is `ferroastro-erfa`.

Large parts of Orekit sit outside the current mission. MISSION.md lists "Earth-satellite operations (SGP4, TLE handling, ground stations)" as a non-goal, and the coverage map marks drag, satellite tides, GNSS, ground measurements, atmosphere and ionosphere models, and the SP3/RINEX/SINEX families as out of scope.

On 2026-12-18 the founder decided to change this. This ADR records that decision and proposes how to carry it out. It changes no existing requirement, milestone or Mercury-ladder crate, and it adds no code.

### Size of the source (inventory of 2026-12-18)
* **Orekit 14.0** (tag `14.0`, commit `884e7fd`, 2026-12-04; Apache-2.0): 2 517 main files, 476 884 lines, about 193 000 code lines (not blank, not comment). Tests: 1 297 `.java` files under `src/test/java`, plus 67 MB of test resources. The jar's own data under `src/main/resources` (about 11 MB: IERS-conventions tables, ITU-R P.834 tables, NeQuick coefficients, DTM2000 and Love-number files, localization) is outside these counts and is handled in §9.
* **Hipparchus 5.0** (tag `5.0`, commit `3d74532`; Apache-2.0, with third-party terms on a few classes, §8), the version Orekit 14.0's `pom.xml` pins. Orekit uses seven modules (core, filtering, fitting, geometry, ode, optim, stat). The part reachable from Orekit is about 60 000–70 000 code lines.
* The largest Orekit blocks are file formats (`files`, about 45 000 code lines, of which CCSDS about 25 000), estimation (about 17 000), analytical propagators (about 15 000), DSST (about 13 000) and `models/earth` (about 19 000). The per-package table is in OREKIT-PORT-PLAN.md §1.
* The Java packages import each other in cycles (for example `time` → `frames` for `EOPHistory`, `utils` → `propagation` for `SpacecraftState`, `data` → `models`, `forces` and `files` for the lazy loaders). A Rust crate graph cannot have cycles, so the port must move or invert these edges.

The working method is that of the [rewrite-rs/skills](https://github.com/rewrite-rs/skills) porting skills (`port-to-rust`, `port-from-java`, `rust-testing`; BSD-3-Clause; read at commit `3401e96`), which `ferroastro-erfa` already follows. Those skills are sized for small and medium libraries and say nothing about numerical tolerances. This ADR adds both.

## Founder decisions (2026-12-18, questionnaire)
* **D-1 Full port.** FerroAstro ports **all of Orekit**, not a selection.
* **D-2 Inside FerroAstro.** The port lives in this repository, as **new `ferroastro-*` crates** in the existing Cargo workspace. There is no separate repository.
* **D-3 Parallel lane.** The port is a lane **next to** the current roadmap. The Mercury ladder stays the flagship.
* **D-4 Inventory and decision first.** The first step is an inventory, this ADR and a phased plan, for the founder's sign-off **before any port code**.

The following are this ADR's reading of those decisions, not the founder's words, and are part of what the sign-off confirms:
* A port (D-1) is a **derivative work** of Orekit and of the Hipparchus parts it uses, under Apache-2.0 (§8), not a clean-room reimplementation.
* A parallel lane (D-3) means that milestones M0–M7 keep their scope, key lists and exit criteria, and that no ladder milestone waits on the port.

## Decision Drivers
* One home per piece of mathematics: generic numerics in ferro-fidelity, astrodynamics in FerroAstro (ferro-fidelity ADR-0001 as amended).
* Correctness you can audit (MISSION goal 1): every ported result is checked against recorded outputs of the pinned source, with pre-registered tolerances (ADR-0004), not asserted.
* The existing evidence must not change. The ladder crates, their vectors and their oracles stay exactly as they are.
* REF-006 relies on Orekit being an **independent** oracle for the ladder crates. Porting Orekit must not silently remove that independence.
* Apache-2.0 attribution is a legal duty (section 4), not a courtesy.
* The port is large (roughly 200–300 PRs). It must advance in small PRs that each end green, and never leave a seam half-moved.

## Considered Options
* **Full port as a derivative work, in FerroAstro, with generic Hipparchus numerics in ferro-fidelity** (chosen; D-1, D-2).
* **Status quo: clean-room reimplementation of selected capabilities, Orekit as an oracle only.** Keeps REF-006 fully independent and the mission narrow. Rejected by D-1.
* **Bindings to the Java library** (a JNI or process-boundary layer that FerroAstro ships permanently; rewrite-rs end state B). Rejected: it brings a JVM into every user's runtime, contradicts the FOSS-Rust, WASM-capable goals (DEP-006), and makes the binding signatures part of the parity unit forever.
* **A separate repository** (for example a dedicated port repository depending on FerroAstro). Rejected by D-2. It would also duplicate CI, the vector schema, the ratchet and the oracle images.
* **A selective port of mission-relevant parts only** (time, frames, orbits, numerical propagation, STM). Rejected by D-1. It remains the natural **order** of the full port (O2–O6 come first).

## Decision Outcome

### 1. End state, recorded first
The end state is **A, full replacement** in rewrite-rs terms: native Rust crates, with no bindings at any time. The JVM runs only inside the oracle container under `ci/oracles/`, to generate recorded outputs. It is never a build or runtime dependency of any crate, and no scaffold binding is written. "Cut-over" (rewrite-rs phase 5) therefore means: the side-by-side oracle job for a crate is retired once its recorded corpus is complete, and the committed corpus stays as the permanent CI baseline.

### 2. Scope and source pin
* The source is **Orekit 14.0** (`884e7fd`) and **Hipparchus 5.0** (`3d74532`). A later upstream release is adopted only by a deliberate re-pin PR that regenerates the corpus and records every changed output (OREKIT-PORT-PLAN.md, phase O0).
* Read-only reference clones live outside every repository, shallow at those tags. They are never vendored or committed.
* Everything in Orekit's `src/main/java` is in scope (D-1), except: code with no caller (rewrite-rs "do not port dead code"), Java-only infrastructure with no behaviour (annotations, the `compiler` package, logging), and the exclusions in §8 and §9. Orekit's jar data in `src/main/resources` is covered by §9.

### 3. The lane
* The port is a lane of its own, the **O-lane**, with phases O0–O13 (OREKIT-PORT-PLAN.md). It is outside the Mercury ladder, as M7 is, and has no exit criterion that any ladder milestone depends on.
* Port crates may **depend on** existing FerroAstro crates. Ladder crates do **not** depend on port crates unless a later ADR decides so for a named crate, with the oracle-independence check of §5.
* The port lane follows every repository rule as is: AGENTS.md rules 1–10, the `ratchet` and evidence gates (ADR-0015), the layer check (`tools/check_layers.py`), `cargo deny`, REUSE, DCO and signing.

### 4. Method: rewrite-rs phases adapted to pre-registered vectors and the ratchet
Each port crate goes through the five rewrite-rs phases, in order. The FerroAstro adaptation:

| rewrite-rs phase | FerroAstro form |
|---|---|
| 1. Inventory and seam | A crate's first PR lists the Java classes it takes, the direction of their dependencies, the cycle edges it breaks (§6) and its seam: the public items whose outputs the corpus records. Docs only. |
| 2. Characterize | Before any Rust in that crate: the oracle runner (§5) records Orekit's outputs for a named input corpus, errors included. The tolerances are **pre-registered** as vectors (ADR-0004) with a rationale, and the corpus is committed with SHA-256 pins. Orekit's own JUnit cases are inputs to the corpus, not the contract. |
| 3. Port leaf-first | One leaf module per PR, lowest dependency first. Each PR ends green, with its slice of the corpus passing. |
| 4. Run both | The committed corpus runs in every PR (`cargo nextest`). The manual `oracles` workflow regenerates it in the isolated image and requires byte-identical data rows, as for `oracle: erfa`. The difference report is read, and every difference is triaged (§5). |
| 5. Cut over | The crate's PORTING.md marks the side-by-side job as retired. The corpus stays. There is no source runtime to delete (end state A). |

Rules carried over unchanged from rewrite-rs, and checked in review:
* **No improving while porting.** No commit mixes a behaviour change or bug fix with the port. A known Orekit bug is ported as is and recorded as a "preserved quirk" in PORTING.md. A fix is a later PR that changes the parity contract with a date and a reason.
* **Behaviour is faithful, structure is not.** The Rust module tree is chosen, not a mirror of the Java packages. Java base classes are not ported one-for-one as traits.
* **The API does not grow.** Each crate exposes the items Orekit exposes that have callers, plus the conventional traits (`Debug`, `Clone`, `Display`/`Error`, `FromStr`, `Default` where meaningful).
* **The algorithm is kept.** A swap needs a recorded decision.
* **Tests are characterized, not rewritten.** Each test is seen failing before it is accepted; failures name the case; errors are matched by variant (stable `FA-Exxxx` code), never by message text; no expected value is computed by the code under test; fixed seeds, no clock, no network.

### 5. Parity contract and oracle
* **One `PARITY-CONTRACT.md` per port crate**, written and merged before the crate's first Rust code, with the same four parts as `ferroastro-erfa`'s:
  1. **Unit of parity:** a public Rust item, fed a recorded input, compared with the recorded output of the corresponding Orekit call. Never "the whole library".
  2. **Acceptable differences (closed list):** (a) floating-point results within the pre-registered tolerance (below); (b) error message text, where the error *kind* matches; (c) names and module paths (the correspondence table maps them); (d) a `Field<T>` pair collapsed into one generic item (§10); (e) anything else only as a named, dated normalization in the contract.
  3. **Unacceptable differences:** a different error kind, or an error where Orekit returns a value or the reverse; a narrowed or widened input domain; observable ordering (event order, file record order, iteration order that reaches output); counts (events found, records written); discrete results (leap-second offsets, calendar fields, integer time parts, enum values), which must match exactly.
  4. **Measurement:** the named corpus, run in CI, with a denominator (inputs and comparisons) and the measured maximum difference per quantity reported in PORTING.md, as `ferroastro-erfa` reports them.
* **Tolerances, and why bit parity is not the goal.** Orekit computes with Hipparchus `FastMath`, whose rounding differs from Rust's `libm`/`std` (492 imports). Bit identity is therefore impossible in general. Each compared quantity gets one of three tolerance classes, pre-registered before the port code:
  * **Exact:** integers, enums, discrete outputs, parsed text fields, and `TimeOffset`'s integer seconds and attoseconds.
  * **ULP-bounded:** closed-form chains of elementary functions (frame matrices, element conversions, polynomial and series models). The bound is k ulp per quantity, with k from a stated error analysis or from the measured spread on a pilot run plus a stated margin, never from the port itself.
  * **Absolute or relative band:** iterative and integrated results (propagation, root finding, estimation). Bands are in physical units with a rationale (for example metres and metres per second at a stated propagation span), measured on the oracle under perturbation of the last bit of the inputs where needed, and registered before the port.
  A tolerance change is a `golden-change` PR with provenance, as for every vector (AGENTS.md rule 1).
* **Triage when outputs differ** (rewrite-rs): (1) the port is wrong, so fix it; (2) Orekit is wrong, so the contract changes, with a date and a reason; (3) the difference is out of scope and becomes a documented normalization. Outcomes (2) and (3) are decisions of the **contract owner** (the maintainer, through the reviewer route), never of the authoring agent, and never silent. A quarantined input without a written reason counts as a failure.
* **Oracle.** The corpus is generated by a Java runner compiled against the pinned Orekit 14.0 and Hipparchus 5.0 jars, in a container image under `ci/oracles/`, built like the existing `ci/oracles/orekit` image (base image by digest, jars by URL and SHA-256, data by pinned commit and tree digest, plain files in and out, never a FerroAstro build inside). The runner uses Orekit's documented API only. Its outputs carry provenance (tool, version, commit, image digest, input file digest) and are pinned by SHA-256 in their vectors.
  * The existing **REF-006 image stays at Orekit 13.1.9 / Hipparchus 4.0.3** and keeps its role. The port oracle is a **separate image** (proposed name `ci/oracles/orekit14`), so that a port re-pin never moves ladder evidence. Whether to merge the two later is an open question (Q5).
* **Independence.** For a port crate, the Orekit oracle is a **parity** oracle: it shows that the port reproduces Orekit, not that Orekit is right. Physical correctness keeps coming from independent oracles. Where a port crate overlaps a FerroAstro capability, the overlap is also checked against FerroAstro's independent evidence (pyerfa for time and frames, JPL products for ephemerides, the analytic oracles for Kepler). REF-006 stays independent because the ladder crates do not depend on port crates (§3) and are not edited from Orekit source.

### 6. Crate layout
* New crates are named `ferroastro-<area>`. Under Apache-2.0 section 6, crate names do not contain "orekit" or "hipparchus"; documentation may say "port of Orekit 14.0".
* The proposed crates, one per phase family, are listed in OREKIT-PORT-PLAN.md §3. Each is placed in `tools/check_layers.py`'s `LAYERS` table by its first PR (a meta-surface change; ORG-011).
* **Reuse rule.** Where FerroAstro already implements a capability with independent evidence (TAI/TT/TDB/TCB/TCG/UTC, IAU 2006 precession and ecliptic frames, SPK types 2 and 3, Kepler and universal variables, point-mass, J₂, relativistic and Lense–Thirring forces, and from M7 the ERFA Earth-orientation chain), the port crate **wraps the FerroAstro crate** instead of porting a second implementation. The parity contract then records the FerroAstro-against-Orekit tolerance. Where Orekit's algorithm differs from FerroAstro's (for example Orekit's own IERS-convention series), the wrapped FerroAstro path is the default and the Orekit algorithm is ported only when a caller needs Orekit's exact numbers; that choice is recorded per crate.
* **Cycle breaking.** The Java cycle edges are removed by moving shared types down (for example `SatelliteSystem`, EOP entry types, the reference ellipsoid) or by inverting an upward edge through a trait defined in the lower crate. Each crate's PORTING.md lists the edges it broke.

### 7. Generic numerics go to ferro-fidelity
Per ferro-fidelity ADR-0001 (as amended 2026-12-13), generic mathematics lives in ferro-fidelity and astrodynamics in FerroAstro:

| Hipparchus part Orekit uses | Home |
|---|---|
| `Field`, `CalculusFieldElement`, `Binary64` | ferro-fidelity L0 `Real` (exists) |
| `Gradient`, `UnivariateDerivative1` and their field forms | ferro-fidelity L0 `Dual<R, N>` (ADR-0013 there) |
| Linear algebra (LU, QR, Cholesky, SVD, eigen, matrix utilities) | ferro-fidelity L2 (`lsq` exists; the rest needs a ferro-fidelity ADR) |
| ODE integrators, events, dense output, secondary equations | ferro-fidelity L2 `ode` (ADR-0012 there), extended beyond DOPRI5/DOP853 to classical RK, Higham–Hall, GBS and Adams–Nordsieck |
| Nonlinear least squares (LM, Gauss–Newton, sequential GN), Kalman filters (EKF, UKF, smoother) | ferro-fidelity L2 (new; ADRs there) |
| Interpolation, polynomials, solvers, quadrature, special functions, random generators | ferro-fidelity (roots, quad, special exist; the rest is new) |
| Orekit's propagator wrappers, measurement and process models, force Jacobians | FerroAstro (astrodynamics) |

The placement of `UnivariateDerivative2`/`DerivativeStructure` (higher-order AD, which ferro-fidelity ADR-0001 currently excludes), of 3D geometry (`Vector3D`, `Rotation`), and of spherical-polygon geometry are open questions (Q2, Q3). ferro-fidelity decides on its own ADRs and roadmap; this ADR only routes. A Hipparchus port into ferro-fidelity is a **derivative work there too**, which changes ferro-fidelity's statement that Hipparchus is an independent oracle (as FerroAstro ADR-0020 item 7 states for itself). That is ferro-fidelity's decision (Q4).

`FastMath` is **not** ported. Port crates use `Real` and its elementary functions; the tolerance classes of §5 absorb the difference.

### 8. Licence and attribution
* **Licence.** Orekit and Hipparchus are Apache-2.0, and Orekit 14.0's runtime dependencies are only the seven Hipparchus modules. Orekit's `LICENSE.txt` is the plain Apache-2.0 text (202 lines, no appendix). **Hipparchus's is not:** its `LICENSE.txt` (469 lines) ends with a "Hipparchus DERIVATIVE WORKS" appendix that reproduces the original terms of code translated from C, Fortran and Python. Those terms travel with any port of that code, in addition to Apache-2.0.
* **Third-party terms inside Hipparchus** (from its `LICENSE.txt` at `3d74532`), and the classes they cover:

  | Hipparchus class | Original | Terms in `LICENSE.txt` |
  |---|---|---|
  | `fitting.leastsquares.LevenbergMarquardtOptimizer` | MINPACK `lmder`, `lmpar`, `qrsolv` | Minpack Copyright Notice (1999) University of Chicago; clause 3 requires the acknowledgment "This product includes software developed by the University of Chicago, as Operator of Argonne National Laboratory" in end-user documentation or in the software |
  | `ode.nonstiff.GraggBulirschStoerIntegrator` (and its field form) | Hairer and Wanner, `odex` | BSD-style, Copyright (c) 2004 Ernst Hairer |
  | `random.MersenneTwister` | Matsumoto and Nishimura C code | BSD-style with a non-endorsement clause |
  | `special.BesselJ` | netlib `rjbesl` (Cody, Argonne) | no licence or copyright statement in the original |
  | `optim.univariate.BracketFinder`, `optim.nonlinear.scalar.noderiv.PowellOptimizer` | SciPy `optimize.py` | SciPy BSD-style licence |
  | Sobol direction-number resource files | Kuo and Joe | BSD-style with a non-endorsement clause |

  The same file also lists code granted to the ASF under Apache-2.0 (the `Erf` inverse after Giles, the `optim.linear` simplex classes, "Copyright 2009 Google Inc."); those need only their copyright lines kept.
* **Rule for derived files with third-party terms.** A Rust file derived from one of these classes carries an SPDX expression `Apache-2.0 AND <id>`, where `<id>` is an SPDX list identifier only if the upstream text matches that licence's text exactly, and otherwise `LicenseRef-<name>` with the text copied verbatim from Hipparchus's `LICENSE.txt` into `LICENSES/LicenseRef-<name>.txt` (REUSE). The copyright line of the original (for example "1999 University of Chicago", "2004 Ernst Hairer") is added as an `SPDX-FileCopyrightText`. The repository's NOTICE gains, in the same PR, the original's acknowledgment where its terms require one (the Argonne sentence for MINPACK) and a pointer to the `LICENSES/` file. This applies **in both repositories**: FerroAstro for anything derived in a port crate, ferro-fidelity for anything derived there (Q4). `special.BesselJ` has no stated terms, so it is not ported from the Java; if needed, it is written from Cody's published algorithm. Which of these classes the lane needs is decided per crate; GBS (O1) and LM (O1, O8, O10) are needed.
* **Per-file provenance (section 4(b), 4(c)).** Every Rust file derived from Orekit or Hipparchus keeps **the copyright lines of its Java header, copied verbatim**, one `SPDX-FileCopyrightText` per line. Orekit headers do not all name CS GROUP: at the 14.0 tag, 1 573 main files open with "Copyright … CS GROUP", and others name another holder (Romain Serra 251, Thales Alenia Space 235, Luc Maisonobe 198, The Johns Hopkins University Applied Physics Laboratory 43, and more) and are only "Licensed to CS GROUP". 81 non-`package-info` files have no copyright line (73 of them say "Contributed in the public domain"; for example `frames/StaticTransform.java`). The template is:
  ```
  // SPDX-FileCopyrightText: <each Copyright line of the Java header, verbatim>
  // SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
  // SPDX-License-Identifier: Apache-2.0
  //! Port of Orekit 14.0 `src/main/java/org/orekit/<path>.java`.
  //! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.
  ```
  **Fallback** for a file whose Java header has no copyright line: the holder of the upstream NOTICE ("2002-2026 CS GROUP" for Orekit, "2016-2021 The Hipparchus project" for Hipparchus, plus "2001-2016 The Apache Software Foundation" where the header is the ASF one), and the header's own statement (for example "Contributed in the public domain") is kept as a comment line. Any "modified" wording in the Java header is kept. Where a file implements an algorithm the Orekit NOTICE credits (SGP4/SDP4, DTM2000, JB2006/JB2008, NRLMSISE-00, HARDISP, the IMCCE work), its module docs repeat that credit. Hipparchus files with third-party terms follow the rule above as well.
* **Attribution test.** Each port crate has a test like `ferroastro-erfa`'s `dep009_attribution.rs`: every derived file carries the SPDX lines, the upstream path and the "Modified" line, and NOTICE carries the upstream section.
* **NOTICE (section 4(d)).** NOTICE gains a section "Third-party code: Orekit 14.0" with Orekit's NOTICE.txt verbatim, and "Third-party code: Hipparchus 5.0" with Hipparchus's NOTICE.txt verbatim plus the acknowledgments the derivative-works terms above require, each with tag and commit and a list of the derived crates. **When:** in the first PR that merges code derived from that project, not before. A NOTICE that credits code the repository does not contain would be inaccurate. ferro-fidelity's NOTICE gains the Hipparchus section on the same condition there.
* **PORTING.md per crate** maps each Rust module to its Java file and marks it modified, which also documents section 4(b).
* **REUSE.** Inline SPDX headers in source files; every `LicenseRef-*` used has its text in `LICENSES/`. Test-resource files taken from Orekit's `src/test/resources` are annotated in `REUSE.toml` with their own holders, and each is checked for its terms before use.
* **Exclusion.** Hipparchus `util/RosenNumberPartitionIterator.java` came from Symja (GPLv3) under a relicensing permission recorded only in a project issue. It is **not ported**. If ever needed, it is written fresh from the textbook.
* **Names.** "Orekit" and "Hipparchus" are not used as product, crate or package names (section 6).

### 9. Orekit data
* `orekit-data` has **no licence file** and is a convenience bundle. It is **never vendored or mirrored**. The port follows the existing pattern (DEP-017, `tests/data/MANIFEST.toml`): each data family is fetched from its primary publisher and pinned by SHA-256.
* Families, and their status until terms are confirmed. **Every terms statement in this list is unverified:** none was read from a fetched terms page (see the last item).
  * Fetch and pin: leap seconds (IERS/USNO), IERS EOP (`finals.all`, `finals2000A.all`, C04), JPL DE440 (already pinned), gravity fields from ICGEM (cite per model; terms unverified), MSAFE solar-flux tables (NASA; terms unverified), CSSI space weather (CelesTrak; "attribution, fetch only" unverified).
  * Fetch only, never committed, flagged for review: JB2008 `SOLFSMY.TXT` and `DTCFILE.TXT` (Space Environment Technologies; redistribution terms unverified).
  * **Excluded** until terms are confirmed: FES2004 ocean-tide coefficients (an AVISO licence, unverified). The IERS Conventions tables are the candidate substitute.
  * Credentialed sources (CDDIS/Earthdata) are fetched only with a CI secret, which is never printed.
  * Orekit's `itrf-versions.conf` is rewritten as FerroAstro's own file, not copied.
* **Orekit's jar resources** (`src/main/resources/assets/org/orekit`, about 11 MB) are data too, and the models that read them cannot be ported without them: IERS-conventions tables for 1996, 2003 and 2010 (about 1.3 MB), the ITU-R P.834 tropospheric grids (about 7.4 MB), NeQuick coefficient files (CCIR and MODIP, about 0.9 MB), the DTM2000 coefficients, a Love-number file, and the message localization files (about 0.6 MB). They are treated like `orekit-data`: each file is traced to its primary publisher, its terms are checked before the first PR that uses it (ITU-R recommendations carry ITU copyright terms of their own), and it is fetched and pinned from that publisher where possible. A file is committed only with its holder and licence in `REUSE.toml`; otherwise it is fetch-only. The localization files are not needed (error text is not part of parity, §5) and are not ported. Until checked, every one of these files is in the "unverified" state.
* **No global data context.** Orekit's `DataContext.getDefault()` (366 calls) becomes an explicit context value passed by reference, built from pinned files. There is no lazily loaded process-wide state.
* `orekit-data` has no licence file, and its README and `pyproject.toml` state no terms. The terms named above for FES2004, JB2008, CSSI, MSAFE and ICGEM were taken from public knowledge, not from fetched terms pages, and are **unverified**. Each is confirmed before the first PR that fetches that family.

### 10. Java-to-Rust mapping rules
These follow rewrite-rs `port-from-java` (MAPPING.md, BOUNDARY.md), decided once here:
* **`Field<T>` twins → one generic item.** The 265 `Field*` classes (about 26 000 code lines) and their `double` twins become one implementation generic over `R: Real`. `f64` and double-double cover the `double` path, `Dual<R, N>` from ferro-fidelity covers `Gradient`. Parity is checked for `f64` against the `double` class and for `Dual` against the `Field` class. Orekit sizes gradients at run time; `Dual` fixes N at compile time, so each use site states its N.
* **Exceptions → `Result`.** `OrekitException` (1 117 throw sites, 373 message keys) and Hipparchus exceptions become typed error enums with stable `FA-Exxxx` codes (AGENTS.md rule 5), one code block per crate. Unchecked exceptions that have a catch site also become `Result`. No panic on user input, no `unwrap` in library code, no `unsafe` (rule 5; port crates use `#![forbid(unsafe_code)]`).
* **No global state.** `DataContext` singletons → explicit context (§9). `static` caches → `OnceLock`/`LazyLock` inside a context, never hidden process state. `synchronized` (142 sites) → a `Mutex` around the data it guards, only where concurrency is real. Results stay deterministic (NUM-006).
* **Class hierarchies.** A closed set (orbit types, position-angle types, the 163 enums) → Rust `enum`. An open set (force models, attitude laws, event detectors) → trait. An abstract class with state → a struct with the shared fields plus a trait, never a supertrait with fields. An interface with one implementation → a struct. Propagators: a `Propagator` trait plus a shared core struct by composition.
* **Builders and drivers.** The 93 `*Builder` classes → typed configuration structs. `ParameterDriver` → an indexed, named parameter vector, which also selects the `Dual` directions.
* **Events.** An event-detector trait (g function, check interval, handler returning an `Action` enum) driven by ferro-fidelity's ODE events. Detectors that mutate during propagation are owned (`&mut`), not shared.
* **Time.** `TimeOffset` (`long` seconds plus `long` attoseconds) is ported exactly as an integer type, so time-scale offsets match bit for bit. It bridges to FerroAstro's two-part `Epoch<Scale, R>` with a stated loss.
* **Frames.** Orekit frames are a run-time parent/child tree; FerroAstro frames are compile-time types (ADR-0001). The proposal is a run-time frame tree in a port crate, with typed accessors where the frame is known at compile time, and the typed frames unchanged. This needs the founder's decision (Q1), because it adds a second frame model beside ADR-0001.
* **Java numeric traps.** Integer overflow in date and leap-second arithmetic: checked or wrapping arithmetic chosen per site, with a corpus case at the boundary. Java `%` on doubles matches Rust `%` (both truncate); `Math.floorMod` and `IEEEremainder` map explicitly. `HashMap` iteration that reaches output → `IndexMap` or `BTreeMap` with the order recorded. Text formats are parsed as bytes or UTF-8, with UTF-16 assumptions checked per parser.
* **Serialization.** Jackson and reflection → `serde` and explicit code.

### Consequences
* Good: FerroAstro gains Orekit's full capability (frames with rates, every orbit type, numerical, analytical and semi-analytical propagation, estimation, CCSDS and the geodesy formats, collision probability) under Apache-2.0 in Rust, with recorded parity evidence.
* Good: the house port pattern (`PORTING.md` plus `PARITY-CONTRACT.md`) scales from ERFA to Orekit unchanged in shape.
* Good: generic numerics land once, in ferro-fidelity, for every consumer.
* Bad: very large. About 193 000 Java code lines in Orekit and 60 000–70 000 in Hipparchus, roughly 200–300 PRs (OREKIT-PORT-PLAN.md). The `Field` collapse reduces this, by an amount not yet measured.
* Bad: the lane depends on ferro-fidelity work that is not yet scheduled there (more ODE methods, linear algebra, nonlinear least squares, Kalman filters, interpolation, possibly higher-order AD).
* Bad: for port crates, Orekit is no longer an independent oracle. Physical correctness rests on FerroAstro's other oracles; this is recorded per crate.
* Bad: about 45% of Orekit's code is Earth-satellite operations, which MISSION.md listed as a non-goal. The amendment there makes that a separate lane, but review and CI load grow accordingly.
* Bad: a few Hipparchus classes (MINPACK-derived LM, `odex`-derived GBS, and others in §8) carry extra licence terms and an acknowledgment duty, in FerroAstro and in ferro-fidelity.
* Bad: some data families (JB2008, FES2004) and some jar resources (ITU-R P.834) have unverified redistribution terms, so the corresponding models may be testable only with fetch-only data, or not at all until terms are confirmed.
* Neutral: no existing requirement, vector, milestone or ladder crate changes. REF-006 keeps its pin.

### Amendments made with this ADR
* MISSION.md, "Non-goals": Earth-satellite operations stay a non-goal **of the Mercury ladder**, and come into scope through the O-lane only once this ADR is accepted.
* AGENTS.md rule 7: Orekit and Hipparchus are Apache-2.0 and not on the clean-room list; **once this ADR is accepted** they may be ported with attribution, in the port lane only. Until then no code is derived from them (D-4). The GPL clean-room list is unchanged.
* COVERAGE-MAP.md: the sentence that neither repository ports Orekit is updated, and statuses are read with this ADR.
* NOTICE: no change now; the plan and its trigger are §8.
* **Needed later, not made here:** [ADR-0020](0020-ferroastro-use-of-ferro-fidelity-ode-layer-and-stm.md) item 7 says neither repository uses Hipparchus source as an implementation reference, so Hipparchus is an independent oracle. If Q4 lets ferro-fidelity port Hipparchus, or a port crate takes Hipparchus-derived code, ADR-0020 item 7 needs a qualification: Hipparchus stays independent only for the code that was not derived from it. That amendment goes with the Q4 decision.

### Confirmation
* Per crate: `PARITY-CONTRACT.md` and pre-registered tolerance vectors merged before its first Rust code; the corpus test cites its requirement (`trace.py --check`); the attribution test passes; `reuse lint` passes.
* The `oracles` workflow regenerates each corpus byte-identically in the pinned image.
* `tools/check_layers.py` places every port crate and finds no cycle; `cargo deny check` finds no JVM or binding dependency.
* Review: no commit mixes a behaviour change with the port; every difference in the report is triaged in writing; ladder crates gain no dependency on port crates.

## Open questions for the founder
* **Q1 Frames.** Add a run-time frame tree in the port lane next to ADR-0001's typed frames (recommended), or require typed frames everywhere?
* **Q2 3D geometry.** `Vector3D` and `FieldVector3D` (387 and 276 imports), `Rotation` and `FieldRotation` (144 more) in a new ferro-fidelity crate (recommended, generic mathematics), or in FerroAstro `core`?
* **Q3 Higher-order AD.** `UnivariateDerivative2` and `DerivativeStructure` (69 import lines in 38 main files, counting `import org.hipparchus.analysis.differentiation.` of `UnivariateDerivative2`, `DerivativeStructure`, their `Field` forms and field factories): a ferro-fidelity ADR-0001 amendment for second-order duals, or a FerroAstro crate?
* **Q4 Hipparchus in ferro-fidelity.** May ferro-fidelity port Hipparchus code (derivative work, attribution there), or must it stay clean-room with Hipparchus as an independent oracle, in which case the Orekit port consumes clean-room numerics and the parity tolerances absorb the difference?
* **Q5 Oracle image.** A separate `ci/oracles/orekit14` image for the port (recommended), or bump REF-006's image from 13.1.9 to 14.0 for both uses?
* **Q6 API shape.** Idiomatic Rust names with a correspondence table in PORTING.md (recommended; `ferroastro-erfa` chose this), or Orekit-shaped names?
* **Q7 Crate granularity and names.** The proposed set of 19 crates in OREKIT-PORT-PLAN.md §3, or fewer, larger crates?
* **Q8 Requirements.** One requirement family for the lane (for example `ORK-xxx`, `draft`) registered in phase O0, or requirements per crate in the existing families?
* **Q9 Lane capacity.** Which sessions carry the lane, and does it share review capacity with M5 and M7 or wait for them?
* **Q10 Data terms.** Who confirms the terms of the `orekit-data` families (FES2004, JB2008, CSSI, MSAFE, ICGEM) and of Orekit's jar resources (ITU-R P.834, NeQuick, IERS-conventions tables, DTM2000), and is a model without testable data ported anyway (with characterization limited to synthetic inputs)?

## More Information
* Inventory and phased plan: [OREKIT-PORT-PLAN.md](../strategy/OREKIT-PORT-PLAN.md).
* rewrite-rs/skills at `3401e96`: `skills/porting/port-to-rust/{SKILL.md, PHASES.md, PARITY-CONTRACT.md, ANTIPATTERNS.md}`, `skills/porting/port-from-java/{SKILL.md, MAPPING.md, BOUNDARY.md}`, `skills/workflow/rust-testing/DIFFERENTIAL-TESTING.md`. Read as methodology text; nothing from it is vendored.
* Counting method: `src/main/java` only; "code" means lines that are neither blank nor comments. Counts are from the clones named in §2, on 2026-12-18.
