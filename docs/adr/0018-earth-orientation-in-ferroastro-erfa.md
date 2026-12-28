---
status: proposed
date: 2026-12-13
decision-makers: owner decisions of 2026-12-13 (founder questionnaire) on mission placement and EOP pinning; founder decision of 2026-12-28 on EOP source roles; the rest is proposed
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# Earth orientation in `ferroastro-erfa`

Related: ADR-0001 (newtypes), ADR-0002/0017 (`Real`), ADR-0003 (ERFA, never SOFA), ADR-0004 (vector provenance), ADR-0009 (oracles, data pins), DEP-009, DEP-010, DEP-017, LIC-003, LIC-004, REF-009, API-001, API-002, PHY-018, [COVERAGE-MAP.md](../strategy/COVERAGE-MAP.md) gap 1 and step 3, [PORTING.md](../../crates/ferroastro-erfa/PORTING.md), [PARITY-CONTRACT.md](../../crates/ferroastro-erfa/PARITY-CONTRACT.md). New draft requirements: PHY-024, PHY-025, PHY-026, PHY-027.

## Context and Problem Statement
`ferroastro-erfa` ports thirty ERFA 2.0.1 routines: time scales, calendars, IAU 2006 precession and the ecliptic, plus the vector and matrix helpers they call. Each is checked against ERFA's own `t_erfa_c.c` values and against pyerfa 2.0.1.5 goldens (REF-009). The coverage map lists Earth orientation as the largest ERFA family not yet ported. It is missing nutation, the CIP and CIO (X, Y and the locator s), the Earth rotation angle, sidereal time, polar motion and the ingestion of Earth orientation parameters (EOP). Without them there is no GCRS ↔ ITRS chain, so FerroAstro cannot place an observer or a vector on the rotating Earth.

This ADR decides five things. First, how much of that family to port and with which IAU models. Second, how the existing parity contract and pyerfa oracle extend to it. Third, how EOP data enter without network access in tests and without committing data whose licence is unclear. Fourth, how the precision backends and the ADR-0001 types apply. Fifth, which milestone it serves. It decides nothing about code beyond that: vectors are pre-registered in a later PR, before any port code (AGENTS.md rule 1, ADR-0004).

**Mission fit, plainly.** No requirement on the ladder (M0–M6) needs Earth orientation:
- PHY-016 (the Horizons cross-check) is heliocentric (`CENTER='500@10'`).
- PHY-017 (the equinox-referred figure) is built from the IAU 2006 p_A, which is already ported.
- The ladder's frames (ICRF, the Mercury mean-orbit frame, the J2000 ecliptic) need no Earth rotation.

Whether M5's DE440 reproduction needs an Earth pole beyond precession (for the Earth-figure and tide terms) has **not been checked**. MISSION.md names SOFA/ERFA among the foundations FerroAstro rebuilds, and its non-goal is "Earth-satellite operations (SGP4, TLE handling, ground stations)". Earth orientation is not that, but most of its users are Earth-observer applications. **This work is therefore outside the current mission ladder.** The owner decided on 2026-12-13 to schedule it as its own milestone, M7, after the ladder (section 6).

## Decision Drivers
* **Licence and provenance.** Port from ERFA (BSD-3-Clause) only, never SOFA, and read no GPL source (ADR-0003, DEP-009, LIC-004).
* **Parity, run both.** Every port is compared with the original C code (pyerfa 2.0.1.5) through the existing `oracles` job, not with documentation alone (PARITY-CONTRACT.md).
* **Data hygiene.** No network in tests. External data are pinned by SHA-256 and never committed while their terms are unclear (ADR-0009, LIC-003, DEP-017; the DEP-017 notes already record IERS EOP terms as UNVERIFIED).
* **Pre-registration.** No bound is set after the result is seen. Numbers that are not yet known are marked "to be measured" or "pre-registered in the vector PR" and are not guessed here.
* **Types carry physics.** UT1 against UTC and TT, and GCRS against ITRS, are exactly the confusions ADR-0001 exists to make compile errors.
* **One model family.** The precession already ported is IAU 2006. The nutation and CIO models must be the ones consistent with it.

## Considered Options

**Model family**
* A. IAU 2006/2000A only: CIO-based chain canonical, equinox-based routes of the same model kept as a cross-check (chosen).
* B. IAU 2006/2000A plus IAU 2000B, the truncated fast nutation.
* C. Everything ERFA has: IAU 1980 (`nut80`, `gmst82`, `eqeq94`), IAU 2000A/B on IAU 2000 precession, and IAU 2006/2000A.

**EOP source and handling**
* D. IERS EOP C04 series, fetched on demand, pinned by SHA-256, never committed. PR-tier tests use synthetic tables written by FerroAstro (chosen).
* E. Commit an IERS snapshot to the repository.
* F. hifitime's UT1 support, which downloads data at run time.

**Where the code lives**
* G. Ports in `ferroastro-erfa`; EOP parsing and interpolation in a new non-port crate; typed frames in `ferroastro-frames` (chosen).
* H. Everything in `ferroastro-erfa`.

## Decision Outcome
Chosen options: **A, D and G**, as follows.

### 1. Scope: the routines to port
All are ported from ERFA 2.0.1 at the tag already pinned in `src/lib.rs` and `NOTICE`. The list below is read from ERFA's function naming and README. The exact set of helpers each routine calls is confirmed against the ERFA 2.0.1 source in the port PR, and NOTICE and PORTING.md are updated in that PR.

| Family | ERFA routines | Requirement |
|---|---|---|
| Fundamental arguments (IERS Conventions 2003) | `fal03`, `falp03`, `faf03`, `fad03`, `faom03`, `fame03`, `fave03`, `fae03`, `fama03`, `faju03`, `fasa03`, `faur03`, `fane03`, `fapa03` | PHY-024 |
| Nutation and the NPB matrix (IAU 2006/2000A) | `nut00a`, `nut06a`, `numat`, `num06a`, `pn06`, `pn06a`, `pnm06a` | PHY-024 |
| CIP and CIO (IAU 2006/2000A) | `xy06`, `s06`, `xys06a`, `bpn2xy`, `c2ixys`, `c2i06a`, `eors`, `eo06a` | PHY-024 |
| Earth rotation and sidereal time | `era00`, `gmst06`, `gst06`, `gst06a`, `ee06a` | PHY-025 |
| Polar motion and the terrestrial chain | `sp00`, `pom00`, `c2tcio`, `c2teqx`, `c2t06a` | PHY-026 |
| Helpers they call that are not yet ported | for example `ry`, `cr` | with their caller |

**Model choices.**
- The canonical chain is **CIO-based**: GCRS → CIRS (X, Y, s) → TIRS (ERA) → ITRS (s′, xp, yp). This is the IERS Conventions (2010) chapter 5 recommendation.
- The **equinox-based** routes of the same IAU 2006/2000A model (`pnm06a`, `gst06a`, `c2teqx`) are ported too. They are cheap, they serve users of the true equator and equinox, and the two routes must agree. That agreement is a self-consistency check, recorded apart from parity (PHY-026).
- The nutation is **IAU 2000A with the IAU 2006 adjustments** (`nut06a`). `nut00a` is ported because `nut06a` calls it.

**Out of scope** (each needs its own ADR or requirement if wanted later):
- IAU 2000B nutation and the IAU 2000-precession routines (`nut00b`, `pn00*`, `pnm00*`, `c2t00*`, `xys00a`, `s00*`, `gmst00`, `gst00*`, `ee00*`); OI-82.
- IAU 1976/1980 (`nut80`, `nutm80`, `obl80`, `gmst82`, `eqeq94`, `pmat76`).
- ERFA's UTC ↔ UT1 routines that call `eraDat` (`utcut1`, `ut1utc`). UTC and leap seconds stay with hifitime (ADR-0003, DEP-010), and `eraDat` is not ported.
- Sub-daily EOP corrections: ocean tides and libration in polar motion and UT1 (IERS Conventions 2010 §5.5.1 and §5.5.3).
- Rates: Earth angular velocity from LOD and velocity transformations between rotating frames. The chain gives rotation matrices, not rotating-frame velocities.
- The relativistic BCRS → GCRS coordinate transformation (IERS Conventions 2010 chapter 10). This ADR deals with axes only (section 5).
- Astrometry (`atci13`/`atco13` family, aberration, light deflection, refraction), geodetic ↔ geocentric (`gd2gc`, `gc2gd`), and anything serving SGP4/TEME (a MISSION non-goal).

### 2. A port under the existing parity contract
This is a port in the sense of PARITY-CONTRACT.md. Its unit of parity, its closed list of acceptable differences, its triage rule and its end state A (replacement; pyerfa only as the oracle) apply unchanged. The contract's tables gain rows in the PR that adds the harness, as the contract itself requires ("changes only in the same commit as the harness").
- **Attribution (DEP-009).** Every new file carries `Apache-2.0 AND BSD-3-Clause`, the NumFOCUS copyright line, the ERFA file it came from and the ERFA licence block. `tests/dep009_attribution.rs` already enforces this for every file under `src/`. NOTICE lists the new routines. Names have no `era` or `iau` prefix.
- **Series tables.** The coefficient tables of `nut00a`, `xy06` and `s06` are large. They are generated from the ERFA 2.0.1 source by a script under `tools/`, keeping the literal text, with the input file's SHA-256 recorded in the generated file's header. This is the pattern of `tools/erfa_dtdb_table.py`. They are never typed by hand, and never taken from the IERS Conventions' electronic tables, whose terms have not been checked. The IERS Conventions (2010, IERS TN 36, public) are read only as documentation of the models.
- **Characterization.** Every ported routine reproduces its `t_erfa_c.c` reference values within ERFA's own `vvd` tolerance, in `f64` and in double-double, from a new vector file (proposed `tests/vectors/erfa-t_erfa_c-earth.toml`).
- **Run both.** A new generator, proposed `tools/goldens/erfa_earth.py`, refuses any pyerfa but 2.0.1.5, as the existing ones do. It writes `tests/goldens/erfa-earth-pyerfa.csv`. The `oracles` workflow's `erfa` oracle regenerates it in the `ci/oracles/erfa` image, and its `check` job adds it to the byte-identical comparison list. The PR-fast tests compare the port with the golden in both backends and report denominators and maxima per quantity, as PORTING.md does today.
  - The golden's EOP inputs (xp, yp, UT1 − UTC, dX, dY) are **synthetic values chosen by the generator**, not IERS data. The golden therefore contains no third-party data.
  - Editing `.github/workflows/oracles.yml`, `ci/` or `tests/goldens/` touches the meta surface (`.github/CODEOWNERS`), so that PR needs a maintainer's approval.
- **Error paths.** No routine in this scope returns a non-zero ERFA status, as far as the ERFA documentation shows; the port PR confirms this per routine. They return plain values (acceptable difference 1). Only EOP ingestion can fail (section 3).

### 3. EOP data
ERFA has no EOP code: its routines take xp, yp, UT1 − UTC (through the UT1 date) and dX, dY as arguments. EOP ingestion is therefore **FerroAstro's own code, not a port**. It is verified by synthetic analytic tests and, in the data tier, against a pinned real file (PHY-027).
- **Source.** The IERS EOP C04 series, as published by the IERS Earth Orientation Centre, is the first supported product: daily values of xp, yp, UT1 − UTC, LOD, dX and dY. The IERS Rapid Service/Prediction Centre's `finals2000A` file, which carries predictions, is a possible second parser, not in this scope (OI-83; superseded below). *Amendment 2026-12-28 (founder decision, "Both, by role"; recorded in [ADR-0023](0023-iss-clock-comparison-viewer.md), amendment 2026-12-28):* C04 is the source for validation and goldens, here and in PHY-027. *Maintainer's reading, not part of the founder's answer:* this applies to this chain; the Orekit parity corpus keeps the USNO pins as parity inputs (ADR-0023 amendment, item 1). USNO `finals2000A`, with its predictions, is the source of the ISS viewer's live and predicted Earth orientation, so its parser is in scope for that viewer. OI-83 is closed.
- **Pinning.** The product is listed in `tests/data/MANIFEST.toml` with URL, file name, SHA-256, size, first retrieval date, publisher and `terms = "Redistribution terms not yet confirmed; download-only, not committed"`, exactly as the JPL products are. `tools/fetch_jpl.py` (or a sibling fetcher sharing its code) downloads it into `$FA_DATA_DIR` with a provenance sidecar. `ferroastro-testdata` locates and re-verifies it.
  - **Known difficulty:** the C04 file is updated as new data arrive, so a pin on a live URL breaks when the file changes. **Owner decision of 2026-12-13:** the pinned artefact is a dated C04 snapshot kept in the CI data cache and pinned by SHA-256. The fetcher refuses any other content. The IERS redistribution terms stay on the legal track (DEP-017).
  - **Pinned 2026-12-19** (founder sign-off on the PR): product `iers-eop-20-c04`, the Earth Orientation Centre's `https://hpiers.obspm.fr/iers/eop/eopc04/eopc04.1962-now` (EOP 20 C04, 0h UTC, dX and dY) as served on 2026-12-19, data to 2026-11-19. `tools/fetch_jpl.py iers-eop-20-c04` fetches it and refuses any later version; `--all` leaves it out (`SNAPSHOT_PRODUCTS`), so runs on an empty cache do not fail once the file is rewritten. No CI job fetches it yet: the data-tier PHY-027 tests that read it, and the CI cache step that keeps the snapshot, come with the EOP code. Until then the pin is **provisional**: no CI data cache holds these bytes, the publisher cannot serve them again, and if no copy survives until the cache step lands the product is pinned again with a new hash.
- **Never committed, never bundled** (LIC-003, DEP-017). No IERS file goes into git, a crate, a wheel, a WASM bundle or an image while the IERS terms are unconfirmed.
- **No network in tests.**
  - PR-tier tests use small synthetic tables written by FerroAstro in the C04 column layout, with values we choose (for example samples of a known polynomial). These may be committed: they contain no IERS data.
  - Data-tier tests read the pinned file from the cache. They skip with a message when it is absent, and fail when `FA_REQUIRE_DATA=1`, as `header.440` tests do (`docs/standards/testing.md` item 9).
- **Interpolation.**
  - UT1 is interpolated as **UT1 − TAI**, which is continuous, never as UT1 − UTC, which jumps by 1 s at a leap second. The leap seconds come from hifitime.
  - The interpolation scheme (linear, or the 4-point Lagrange form common in IERS practice) is fixed in the vector PR before code.
  - Its first check is analytic: on a synthetic table sampled from a polynomial of the degree the scheme reproduces exactly, interpolation returns the polynomial.
  - An independent oracle for real-file interpolation is chosen in the vector PR: Orekit 13.1.9 in the existing image (REF-006), if its EOP interpolation uses the same scheme. Adding astropy would need a REF change (OI-84).
- **Refusal, not extrapolation.** An epoch outside the table's span is an error with a stable `FA-Exxxx` code (AGENTS.md rule 5), assigned in the implementing PR. A caller who wants zero EOP must say so explicitly, through a named "no EOP" value.
- **Licence of hifitime's UT1 support (option F).** It is not used. As far as is known it fetches a JPL EOP file at run time behind a non-default feature; this has **not been checked** against hifitime 4.3.1. Either way it would conflict with the no-network rule and with the IERS source chosen here.

### 4. Precision backends
- Every port is generic over `Real` (ADR-0002, ADR-0017) and runs ERFA's operations in ERFA's order at `R = f64`, with no fused multiply-add. This is the instance that must match ERFA.
- As in the existing ports (PORTING.md, intended divergence 2), the series coefficients and the fundamental-argument polynomials stay **binary64 literals in every backend**. They are model values, not exact decimals.
- Double-double therefore gives arithmetic consistency (summing several hundred terms without f64 round-off), **not** a more accurate Earth. The accuracy of IAU 2006/2000A against the real Earth is a property of the model. It is quoted from IERS Conventions 2010 chapter 5 in the requirement notes once read; it is not a pass criterion.
- So is the size of the celestial pole offsets dX, dY, which the model omits (for example the free core nutation). That size is **to be measured** from the pinned C04 file.
- For scale (derived, not a bound): 1 ms of UT1 error rotates the Earth by about 15 mas, about 0.46 m at the equator. No bound in PHY-024…027 is tighter than the EOP or model error it ignores without saying so.
- Defined decimal constants that ERFA rounds to binary64 (for example the ERA constants) are exact to 106 bits in double-double, under acceptable difference 3 of the contract. Which constants qualify is listed in the port PR.

### 5. Types, frames and errors (ADR-0001)
- **Time.** A new time-scale marker `Ut1` in `ferroastro-core`. UT1 is not a fixed function of TT, so `Epoch<Ut1>` is obtainable only through an explicit EOP value. There is no `Convert` implementation without EOP, so passing a UTC or TT epoch where UT1 is required fails to compile (PHY-025, API-001 `trybuild`). Nutation and precession take `Epoch<Tt>`. ERA takes `Epoch<Ut1>`. GMST and GST take both, as ERFA does.
- **Frames.** New frame markers `Gcrs`, `Cirs`, `Tirs` and `Itrs`. `ferroastro-frames` provides the typed rotations GCRS ↔ CIRS ↔ TIRS ↔ ITRS and the composed GCRS ↔ ITRS rotation, each taking the epochs and an EOP record. The raw ERFA-shaped functions stay in `ferroastro-erfa` (L1, `no_std`), as today.
- **ICRF and GCRS.** Going from FerroAstro's `Icrf` (barycentric axes) to `Gcrs` is an **explicit, named axes relabel**. Its documentation says that it ignores the relativistic BCRS → GCRS transformation, whose size for a given use is to be stated by that use. It is not an implicit `From` (OI-85).
- **Equinox-based frames.** True of date and mean of date get no frame markers in this scope. Their matrices are available as ERFA-level functions only.
- **Errors.** EOP parsing, pin mismatches and out-of-range epochs get stable `FA-Exxxx` codes and `thiserror` enums (API-002). The code block is chosen in the implementing PR. The ports themselves add no error variants unless the port PR finds a non-zero ERFA status.
- **Layers.** EOP ingestion needs `std` (file I/O). It goes in a new crate, proposed `ferroastro-eop`, whose layer is fixed in `tools/check_layers.py` by its PR. The proposal is L2, alongside `ferroastro-time`. `ARCHITECTURE.md` is updated there.

### 6. Milestone
**Owner decision of 2026-12-13 (founder questionnaire):** Earth orientation is its own milestone, **M7 Earth orientation**, scheduled after the current ladder. ROADMAP.md lists it after the existing milestones.
- Key list: PHY-024, PHY-025, PHY-026 and PHY-027.
- Entry: the vector PR (Confirmation, step 1) is merged before any port code. It landed as two PRs, #88 and #89 (Confirmation, step 1), and the entry needs both.
- Exit: PHY-024…PHY-027 are `verified`.

The requirements keep `parent: null` (no ladder parent) and stay `draft`. M7 is not part of M5, unless the DE440 Earth-figure and tide work turns out to need the nutated pole (open question below).

### Consequences
* Good, because the largest unported ERFA family gets one design that reuses the parity contract, the oracle image, the attribution test and the data-pin machinery that already work.
* Good, because UT1/UTC/TT and GCRS/ITRS mix-ups become compile errors, and EOP gaps become errors instead of silent extrapolation.
* Good, because the goldens contain only synthetic EOP inputs, so no IERS data enter the repository.
* Bad, because the series tables add several thousand generated lines to a `crit:high` crate, and the review burden is real even with a generator.
* Bad, because the live-updating C04 file does not fit a SHA-256 pin cleanly, so data-tier tests depend on the dated snapshot in the CI cache (approved by the owner on 2026-12-13).
* Bad, because the work serves no ladder rung. It is scheduled as M7, after the ladder, but its PRs still compete with ladder work for review time.
* Neutral: the equinox-based ports add little code but a second route that must be kept consistent.

### Confirmation
Nothing is enforced yet: this ADR adds draft requirements only. The confirmation is a sequence of PRs, each pre-registering its bounds before the code it bounds:
1. **Vector PR** (no port code).
   - `tests/vectors/erfa-t_erfa_c-earth.toml`, carrying the `t_erfa_c.c` values with ERFA's `vvd` tolerances.
   - `tests/vectors/earth-orientation.toml`, carrying the parity bounds. Proposed IDs: `PYERFA-NUT06A-MAX-DIFF`, `PYERFA-XYS06A-MAX-DIFF`, `PYERFA-C2I06A-MAX-DIFF`, `PYERFA-PNM06A-MAX-DIFF`, `PYERFA-EO06A-MAX-DIFF`, `PYERFA-ERA00-MAX-DIFF`, `PYERFA-GMST06-MAX-DIFF`, `PYERFA-GST06A-MAX-DIFF`, `PYERFA-EE06A-MAX-DIFF`, `PYERFA-UT1-MAX-DIFF`, `PYERFA-SP00-MAX-DIFF`, `PYERFA-POM00-MAX-DIFF`, `PYERFA-C2T06A-MAX-DIFF` and `PYERFA-C2IXYS-DXDY-MAX-DIFF`.
   - The self-consistency bounds: `ERFA-GST-ERA-EO-MAX`, `ERFA-C2T-CIO-EQX-MAX`, `GCRS-ITRS-ROUNDTRIP-F64-MAX` and `GCRS-ITRS-ROUNDTRIP-DD-MAX`.
   - The EOP bounds: `EOP-INTERP-POLY-MAX`, `EOP-UT1-LEAP-CONTINUITY-MAX`, `EOP-NODE-EXACT` and `EOP-ORACLE-INTERP-MAX`.
   - Every bound is marked PROVISIONAL with a derived rationale until a maintainer approves it. The golden generator, the golden and the `oracles` workflow entry also land here.
   - **Landed as two PRs (TST-004: a golden lands after the PR that adds its generator).** #88 (part 1/2) added the `t_erfa_c.c` vectors, the self-consistency and EOP bounds and the pyerfa generator, and extended the existing ERFA oracle image and runner (`ci/oracles/erfa/Dockerfile`, `tools/oracles/erfa_runner.py`, `tools/oracles/run_oracles.sh`) to run that generator, with no golden and no `PYERFA-*` rows. #89 (part 2/2) added the goldens `tests/goldens/erfa-earth-pyerfa.csv` and `erfa-ut1-pyerfa.csv`, the 15 `PYERFA-*-MAX-DIFF` rows and the `oracles` workflow entry. Step 1, and the M7 entry condition of section 6, are met only with both merged; port work waits on #89.
2. **Port PR(s)** for PHY-024, then PHY-025 and PHY-026: the ports, NOTICE, PORTING.md and PARITY-CONTRACT.md rows, and tests citing the requirements.
3. **EOP PR** for PHY-027: the manifest entry (human-owned), the fetcher, the crate, the synthetic fixtures and the data-tier test.

Each PR's checks: `t_erfa_c.c` vectors in both backends; pyerfa golden comparisons in PR-fast CI; the `oracles` workflow's byte-identical regeneration; `tests/dep009_attribution.rs`; `trybuild` compile-fail cases (API-001); `cargo deny check`; `reuse lint`; `trace.py --check`.

## Pros and Cons of the Options
### A. IAU 2006/2000A only (chosen)
* Good, because it is consistent with the IAU 2006 precession already ported and is the current IAU/IERS standard.
* Good, because it keeps the port and review to one model family.
* Bad, because users who want the fast 2000B approximation, or the 1980 models for legacy data (for example the IAU 1980 nutation angles in the DE ASCII files), are not served.

### B. Add IAU 2000B
* Good, because it is much cheaper to evaluate.
* Bad, because its accuracy is far coarser than 2000A (ERFA's `nut00b` notes give about 1 mas over a limited date range; to be re-read when it is ported). Its ERFA companions use IAU 2000 precession, not the 2006 precession FerroAstro has, so it is not a drop-in mode.

### C. All of ERFA's Earth-orientation models
* Good, because it is complete.
* Bad, because it roughly triples the port and review for models no requirement asks for. The 1980 and 2000 models also bring their own precession, which conflicts with the IAU 2006 choice.

### D. IERS C04, fetched and pinned (chosen)
* Good, because it follows the JPL pattern exactly and commits no data of unclear licence.
* Bad, because the file updates continuously, so pinning needs a dated snapshot in the CI cache (approved 2026-12-13).

### E. Commit an IERS snapshot
* Bad, because the IERS redistribution terms are unconfirmed (DEP-017 notes; Journal #5 open question 5). This option is excluded until they are.

### F. hifitime UT1
* Bad, because it fetches at run time (not checked for 4.3.1), uses a different source, and conflicts with the no-network rule.

### G. Split crates (chosen)
* Good, because `ferroastro-erfa` stays a pure `no_std` port whose parity contract covers everything in it.
* Bad, because it adds a crate.

### H. Everything in `ferroastro-erfa`
* Bad, because file parsing needs `std`, and code that is not a port would fall under a contract written for ports.

## Owner decisions and open questions
Decided by the owner on 2026-12-13 (founder questionnaire):
1. **Mission scope and schedule.** Earth orientation becomes its own milestone, M7, after the current ladder (section 6 and ROADMAP.md). By scheduling it, the owner also settled the non-goal boundary: Earth orientation is not "Earth-satellite operations".
2. **Pinning a live file.** A dated IERS C04 snapshot, kept in the CI cache and pinned by SHA-256, is approved (section 3). The IERS redistribution terms stay on the legal track (DEP-017).

Moved to [OPEN-ITEMS.md](../requirements/OPEN-ITEMS.md) on 2026-12-13:
- OI-82: whether IAU 2000B or IAU 1980 is wanted.
- OI-83: C04 only, or also `finals2000A`. Closed 2026-12-28 (section 3 amendment): both, by role.
- OI-84: the interpolation oracle.
- OI-85: the `Icrf` → `Gcrs` axes relabel.

Still open here:
- **M5 link.** Does DE440's Earth-figure and tide model need the Earth pole with nutation? This is to be checked against the DE440 paper, together with ADR-0019 ([#85](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/85)). If it does, part of PHY-024 moves into M5. Otherwise M7 stays separate from M5.

## More Information
* ERFA 2.0.1, https://github.com/liberfa/erfa (BSD-3-Clause), tag `v2.0.1`: the source to port, already pinned in `crates/ferroastro-erfa/src/lib.rs`.
* pyerfa 2.0.1.5: the oracle (REF-009), already pinned in `ci/oracles/erfa/Dockerfile`.
* G. Petit and B. Luzum (eds.), *IERS Conventions (2010)*, IERS Technical Note 36, chapter 5 (transformation between the ITRS and the GCRS). It is read only as documentation of the models; section numbers cited above are to be re-checked when the requirements' notes are written.
* No SOFA file and no GPL source was read for this ADR.
