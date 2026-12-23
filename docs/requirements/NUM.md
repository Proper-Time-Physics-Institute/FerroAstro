<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# NUM — Numerical methods, precision and the precession estimator

**Scope.** These requirements cover the integrators FerroAstro provides, when arithmetic beyond f64 is used and how, how a perihelion-precession rate is extracted from a trajectory so that it matches the published observable, the equations of motion for each ladder rung, and performance for N ≈ 10–350 bodies. Source: Journal #4 (`docs/strategy/journal/04-numerical-methods.md`). Architectural decisions adopted in the Journal #4 lead review: IAS15 is the default integrator; ABM13 with the mixed double-double scheme is the "ephemeris mode" for DE440 reproduction; the Moon is integrated geocentrically; bodies are tiered (Major/Minor/Ring); the Park 2017 estimator is the canonical observable; the 80-bit x87 path is dropped.

Evidence labels from the journal: **[V]** checked against the primary source; **UNVERIFIED** from memory, a secondary source or an estimate; *(derived here)* the author's own arithmetic. See [OPEN-ITEMS.md](OPEN-ITEMS.md).

---

### NUM-001 — IAS15-class Gauss–Radau integrator (default)

```yaml
id: NUM-001
title: "IAS15-class adaptive 15th-order Gauss–Radau integrator with compensated summation"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide an IAS15-class adaptive 15th-order Gauss–Radau
  integrator with Rein–Spiegel step control and compensated summation of the
  state update. It SHALL accept velocity-dependent forces through the
  predictor–corrector iteration, with at most 12 iterations and convergence
  judged on δb₆. It is the default integrator for science runs and all rungs.
acceptance: >-
  Passes the Kepler and Kozai tests of Rein & Spiegel 2015. In f64 the energy
  error grows as t^(1/2) (Brouwer's law) over ≥ 10⁹ steps; NUM-023 fits the
  slope.
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.2, TL;DR 1 and NUM-001;
  Rein & Spiegel 2015, MNRAS 446, 1424, doi:10.1093/mnras/stu2164.
parent: null
related: [NUM-023, DEP-008, LIC-001, PHY-001, PHY-005]
notes: >-
  Clean-room implementation from the paper only (DEP-008). Typical cost ~15
  force evaluations per step (derived here: ~7 × ~2 iterations).
  MILESTONE SPLIT (maintainer decision of 2026-11-22, decision record: issue
  #70, taken after the milestone audit of main at e86984d; it
  follows the deferral of 2026-11-08 in issue #34): in
  docs/strategy/ROADMAP.md the clause "in f64 the energy error
  grows as t^(1/2) over ≥ 10⁹ steps" is an M5 item; the rest of this
  requirement (the integrator, and the Kepler and Kozai tests) stays in M1.
  The acceptance text is unchanged. Issue #34: under both IAS15 predictors the
  f64-evaluated energy error sits at its evaluation floor, so the present
  check cannot measure Brouwer growth and is to be redesigned at M5. Status
  unchanged (draft).
  KOZAI TEST (added 2026-11-23, not yet run in CI): the Kozai-Lidov test of
  Rein & Spiegel 2015, Sec. 4.3 is
  crates/ferroastro-integrators/tests/ias15_kozai.rs
  (kozai_lidov_cycle_matches_rein_spiegel_2015 and
  kozai_lidov_cycle_is_scale_independent, PR tier), with every set-up value
  and bound in tests/vectors/ias15-kozai.toml. The bounds were
  pre-registered: the vector file was committed before the test was written
  or run. The paper gives no initial phases or eccentricities; the test's
  choices are in the notes of vector IAS15-KOZAI-EMAX. First run, local
  (rustc 1.99.0, default Ias15Config, f64; not CI evidence), in G = 1
  units and in km, s units respectively: e_max 0.993070 and 0.993070
  against 0.992 ± 0.005 (met); cycle length 1899.5 and 1899.5 binary
  periods against [1000, 10000] (met); largest |dL|/|L| 4.07e-15 and
  2.73e-15 against ≤ 1e-14 (met); step counts 182033 and 182034, ratio
  1.000005 against 1 ± 1 % (met); 0 unconverged steps; largest |dE/E| over
  the cycle 1.018e-11 and 1.131e-11 against the pre-registered ≤ 1e-11:
  NOT MET, so both tests FAIL as committed. The bound was not moved. The
  worst energy samples are transient, at the eccentricity maximum (near
  1382 and 1393 binary periods, e = 0.993); at the end of the cycle |dE/E|
  is 1.10e-13 and 7.79e-13 (reported, not asserted). The paper states
  "a precision 10^-12" without saying whether that is the end-of-run or the
  worst error; the pre-registered quantity is the worst sample.
  KOZAI RULING (maintainer decision of 2026-11-23, decision record: issue
  #70): the worst energy error is asserted on the integrator's full
  compensated state (x − x_comp, v − v_comp, read through the public
  Ias15::snapshot), with the bound 1e-11 unchanged. This changes the
  vector's quantity after the first measurement (post hoc; recorded in the
  notes of vector IAS15-KOZAI-ENERGY-ERROR, a golden change). Cause of the
  1e-11 peak: about 80 % is the rounding of the exposed f64 positions at
  pericentre (binary 3.3 au from the origin; one ulp at 0.0073 au
  separation ≈ 9e-12 in energy), whose lost bits IAS15 holds in its
  compensation words; double-double IAS15 gives 1.2e-23. Measured with
  the compensated state, local (rustc 1.99.0, not CI evidence): 1.808e-12
  (G = 1) and 1.705e-12 (km, s) against ≤ 1e-11 (met); both Kozai tests
  pass. The rounded-f64-state values (1.018e-11 and 1.131e-11) are still
  printed, reported only.
  KNOWN LIMIT (issue #74): on this problem in f64, IAS15's step size
  collapses at epsilon 1e-10 and 1e-11 (to about 1e-17 binary period near
  high eccentricity; the run never finishes), so the paper's variation of
  the precision parameter over many orders of magnitude is not reproduced.
  The default epsilon (1e-9) is unaffected. A fix is planned in the next
  wave.
```

### NUM-002 — Fixed-step ABM PECE/PECEC integrator (ephemeris mode)

```yaml
id: NUM-002
title: "Fixed-step Adams–Bashforth–Moulton PECE/PECEC, order 8–14, default 13"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide a fixed-step ABM PECE/PECEC integrator with
  configurable order 8–14 (default 13) and a high-order Runge–Kutta start-up
  (e.g. DP8 at h/8). The accumulators SHALL be generic over `Real`.
acceptance: >-
  On a model equivalent to Subbotin et al. 2023 (40-yr EIH, ABM13 PECEC,
  h = 1/16 d) the f64-versus-mixed-DD trend of their Table 1 is reproduced
  (Mercury: f64 2.47 m versus mixed DD 8.4 mm).
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.1, §1.2 and NUM-002;
  Subbotin, Kodukov & Pavlov 2023, CeMDA, doi:10.1007/s10569-023-10139-2,
  Table 1.
parent: null
related: [NUM-006, NUM-007, NUM-024]
notes: >-
  Whether production EPM uses exactly order 13 and h = 1/16 d is UNVERIFIED;
  the EPM-based study configuration is [V].
```

### NUM-003 — Gauss–Legendre IRK reference integrator

```yaml
id: NUM-003
title: "Gauss–Legendre IRK (s = 8, order 16) reference integrator"
status: implemented
criticality: medium
verification: test
statement: >-
  FerroAstro SHALL provide a Gauss–Legendre implicit Runge–Kutta reference
  integrator (s = 8, order 16) using the Hairer–McLachlan–Razakarivony
  round-off-aware implementation.
acceptance: >-
  Integrating forward then backward returns the initial conditions to
  round-off, and results agree with NUM-001.
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.2 and NUM-003; Hairer,
  McLachlan & Razakarivony 2008, BIT 48, 231, doi:10.1007/s10543-008-0170-3;
  Antoñana et al. 2022, CeMDA, doi:10.1007/s10569-022-10081-9.
parent: null
related: [NUM-001, NUM-023]
notes: >-
  Derived here: Gauss collocation on the velocity-form ODE in (x, v) is
  symmetric but not canonically symplectic once p ≠ mv.
  STATUS 2026-11-23: implemented, NOT verified (maintainer decision of
  2026-11-23, decision record: issue #70). The status
  `verified` proposed on 2026-11-22, after the milestone audit of main at
  e86984d and with the limits below disclosed for the maintainer's ruling,
  is withdrawn. Reason: the statement promises a "round-off-aware
  implementation", and the one test that measures that,
  nightly_irk16_compensation_gain_pre_registered (vector
  IRK16-COMPENSATION-GAIN-MIN), misses its pre-registered bound (gain 1.98
  against ≥ 3). OI-80 blocks `verified`.
  Evidence for the acceptance text. Forward then backward:
  crates/ferroastro-integrators/tests/irk16_checks.rs::irk16_forward_then_backward_returns_to_the_initial_state
  (vector IRK16-KEPLER-FWD-BACK-REL, 100 orbits each way), passed in `ci` run
  45030787159 (push to main at e86984d, 2026-11-22; job `rust`,
  FA_REQUIRE_DATA=1); the same file checks the order conditions B(16) and
  C(8), the checkpoint and, post hoc, the observed order in double-double
  (see KNOWN FAILURES below). Agreement with the NUM-001 integrator (IAS15):
  crates/ferroastro-propagate/tests/data_wh_irk16_de440.rs::data_wh_irk16_and_ias15_ten_years_vs_de440_bsp
  asserts vector IRK16-DE440-RESIDUAL-CONSISTENCY (Mercury's maximum residual
  against de440.bsp over 10 yr differs between IRK16 and IAS15 by at most 1e-3
  km) and passed in the scheduled `ci` run 43900563234 (job `data`, main at
  28d0fe0, 2026-11-16) with a difference of 2.491e-6 km. That run is ten
  commits before e86984d; none of them changes ferroastro-integrators or this
  test. The stronger 1000-yr
  checks (vectors IRK16-FWD-BACK-1000YR-DR and IRK16-VS-IAS15-1000YR-DR,
  crates/ferroastro-propagate/tests/nightly_wh_irk16.rs) are nightly tier:
  their last recorded run is the local one of 2026-10-21 (IMPLEMENTATION-NOTES
  WP29) and is not CI evidence. NUM-001 itself is not verified (M1; its ≥
  10⁹-step clause is M5).
  KNOWN FAILURES that cite this requirement (disclosed 2026-11-22). Three
  nightly-tier tests in the same file, irk16_checks.rs, cite NUM-003 and are
  registered known failures in ci/nightly-known-failures.toml. Their bounds
  were pre-registered and have not been moved. Last values, all measured
  locally on 2026-11-12 (M5 review fixes); the nightly tier has not run in CI:
  (1) nightly_irk16_i2_pre_registered_f64_order, vector IRK16-OBSERVED-ORDER:
  observed order 0.685 against 16.25 ± 2.25; in f64 both errors are at
  round-off, so the design cannot measure the order.
  (2) nightly_irk16_i2b_pre_registered_dd_order, vector
  IRK16-OBSERVED-ORDER-DD: 11.79 against 16.25 ± 2.25 in double-double; the
  pair of 12 and 16 steps per orbit falls on a pre-asymptotic dip.
  (3) nightly_irk16_compensation_gain_pre_registered, vector
  IRK16-COMPENSATION-GAIN-MIN: gain 1.98 against a pre-registered ≥ 3 (the
  plain update's error over the compensated one's, each against a
  double-double twin).
  These concern two clauses of the statement, "order 16" and
  "round-off-aware", not the acceptance text (forward then backward; agreement
  with NUM-001). What supports those two clauses is post hoc. Order: the only
  asserting order check is I2c,
  irk16_has_order_sixteen_on_a_kepler_orbit_in_double_double, a least-squares
  slope over 24, 32, 40 and 48 steps per orbit (16.21 at WP29). It was chosen
  after I2 and I2b failed and after a diagnostic sweep, so it is not a
  pre-registered confirmation, and its interval [14, 18.5] also accepts order
  14 (IMPLEMENTATION-NOTES WP29, plan addendum 2 and item 1; reviewed by the
  maintainer on 2026-11-12 through the #18 questionnaire, which restored I2
  and I2b as known failures). Compensation: the only passing check is
  irk16_compensated_update_changes_and_reduces_the_error, a structural test
  with no tolerance (the compensated and the plain run differ, and the
  compensated one is closer to the double-double twin), written after the
  1.98 result (IMPLEMENTATION-NOTES, M5 review fixes, SF4/X2). No maintainer
  ruling on the X2 failure itself was found in IMPLEMENTATION-NOTES; its
  entry stays in the known-failure list. I2c and the structural test passed
  in `ci` run 45030787159.
  REPRODUCTION 2026-11-22/23: the three known failures were reproduced in a
  local nightly-tier run of main at e86984d on the pinned rustc 1.99.0, with
  the same values to the digits recorded in ci/nightly-known-failures.toml:
  (1) 0.6851458495289251; (2) 11.79131228864861; (3) 1.9819911479795123.
  The log is kept outside the repository: this is a local run, not CI
  evidence.
  DECISION (maintainer, 2026-11-23; decision record: issue
  #70): NUM-003 is held at `implemented`, for the reason
  given at STATUS 2026-11-23 above. OI-80 blocks `verified`: resolve the
  compensation-gain shortfall, and replace or retire the two order tests
  whose design cannot measure the order (I2 in f64 at round-off; I2b on a
  pre-asymptotic pair), each with a pre-registered bound.
```

### NUM-004 — Wisdom–Holman / WHFast fast rung

```yaml
id: NUM-004
title: "Wisdom–Holman / WHFast with symplectic correctors for Newtonian + GR-potential rungs"
status: draft
criticality: medium
verification: test
statement: >-
  FerroAstro SHALL provide a Wisdom–Holman / WHFast integrator (Jacobi or
  democratic-heliocentric coordinates) with symplectic correctors for the
  Newtonian and GR-potential rungs. The documentation SHALL state that full EIH
  is not supported in WH.
acceptance: >-
  Newtonian Solar-System energy error stays bounded over 10⁶ yr. The docs
  contain the EIH-unsupported statement.
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.2, §1.3 and NUM-004;
  Wisdom & Holman 1991, AJ 102, 1528; Rein & Tamayo 2015, arXiv:1506.01084.
parent: null
related: [NUM-005, DEP-008]
notes: >-
  Clean-room from the papers (DEP-008). WH 1991 and the Rein & Tamayo
  volume/page are UNVERIFIED citations.
```

### NUM-005 — Saha–Tremaine pseudo-velocity 1PN extension of WH

```yaml
id: NUM-005
title: "Saha & Tremaine 1994 pseudo-velocity 1PN extension of WH (optional rung)"
status: draft
criticality: medium
verification: test
statement: >-
  FerroAstro SHALL implement the Saha & Tremaine 1994 pseudo-velocity 1PN
  extension of WH (Kepler-drift time rescale, p⁴ sub-drift, 1/r² kick) as an
  optional rung.
acceptance: >-
  Mercury precession = 42.98 ″/cy ± 10⁻³, and the mean motion is correct when
  compared with R3 integrated under NUM-001.
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.3 and NUM-005; Saha &
  Tremaine 1994, AJ 108, 1962, doi:10.1086/117210.
parent: NUM-004
related: [PHY-004, PHY-005]
notes: >-
  The coefficients of the extracted H_PN must be cross-checked against the
  typeset paper (UNVERIFIED). Covers only the dominant Sun–planet 1PN terms, not
  full EIH.
```

### NUM-006 — Arithmetic generic over a `Real` trait

```yaml
id: NUM-006
title: "All arithmetic generic over Real with f64, double-double and optional f128 backends"
status: draft
criticality: high
verification: test
statement: >-
  All arithmetic SHALL be generic over a crate-owned `Real` trait with backends
  f64, double-double (FMA-based TwoProd) and optional f128. The precision mode
  SHALL be a type parameter resolved by monomorphisation, not a runtime
  switch. There SHALL be no dependency on x87 80-bit arithmetic.
acceptance: >-
  The crate compiles with each backend by monomorphisation, and the f64-path
  benchmark is unchanged relative to a non-generic f64 baseline. "Unchanged"
  is measured as the ratio of medians (candidate / baseline) of alternated
  Criterion runs and must lie within ±2 % (PROVISIONAL band, vector
  NUM006-F64-BENCH-RATIO).
source: >-
  docs/strategy/journal/04-numerical-methods.md §2 and NUM-006.
parent: null
related: [DEP-007, DEP-012, API-001]
notes: >-
  Benchmark band added 2026-10-20 (build-evidence sync; it quantifies
  "unchanged" and loosens nothing). Evidence (WP7, m3-newtonian-nbody):
  tools/bench_num006.py runs a baseline and a candidate commit in detached
  worktrees, alternating Criterion ias15_sun_mercury/propagate_1_julian_year
  for 5 rounds, and compares medians of medians with the vector. Measured
  against the non-generic baseline c5fd5a0: 0.9922, 0.9846 and 1.0048 for
  three WP7 candidates. The machine is shared (load ~13 on 32 cores; a single
  round showed a 6.5 % spread), so the 2 % band is PROVISIONAL and NEEDS HUMAN
  REVIEW (WP7 item 2). Monomorphisation: crates/ferroastro-real/tests/num006_backends.rs (f64 and double-double on stable; f128 matches DD to
  ≤ 8.2e-33 on nightly only, compiled out on stable).
  AUTHORITATIVE over DEP-007 for the numerical contract (backends, FMA TwoProd,
  zero-cost f64, no x87). DEP-007 remains the dependency-side statement of
  which components must be generic and that f128 is nightly-only behind a
  non-default feature. Cost of f64 + compensated summation (~1.1–1.3×) and of
  emulated f128 are UNVERIFIED estimates; Rust f128 is nightly-only and its
  math/wasm32 support is UNVERIFIED.
  MOVED 2026-11-30 (ADR-0017): the arithmetic part (the `Real` trait, its
  backends and their monomorphisation tests, including
  crates/ferroastro-real/tests/num006_backends.rs and the unit tests in its
  src/) moved to ferro-fidelity-real, where ferro-fidelity's NUM-003 states it
  and the evidence lives at the pinned commit
  c4e7fd431acd4e4c0fe72d123b4b0fb95d0cc91f. The FerroAstro part stays
  here: the benchmark band (NUM006-F64-BENCH-RATIO) and the tests in other
  FerroAstro crates that cite NUM-006. The thin test
  crates/ferroastro-real/tests/pinned.rs checks through the shim that the
  pinned f64 backend is the inherent binary64 arithmetic bit for bit and that
  the double-double backend is reachable. Re-pinned 2026-12-23 (ADR-0017
  amendment) at 02473a87365297b4256761cb4ea492e79bed22bd,
  together with ferro-fidelity-fft; FerroAstro's full test suite passes
  unchanged at the new pin.
```

### NUM-007 — Ephemeris precision mode (mixed double-double)

```yaml
id: NUM-007
title: "Ephemeris precision mode: Subbotin mixed double-double scheme"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide an "ephemeris precision mode" implementing the
  Subbotin mixed scheme: state, integrator sums and coefficients in
  double-double; forces in f64.
acceptance: >-
  In ephemeris mode, Mercury's round-off over 40 yr is ≤ 3 cm relative to a
  full double-double run in mixed double-double (measured 2.04 cm, WP25
  run 2); Subbotin et al. 2023's 8.4 mm is reported (maintainer decision 2026-11-12, #18 review; previously: "≤ 1 cm").
source: >-
  docs/strategy/journal/04-numerical-methods.md §2 and NUM-007; Subbotin et al.
  2023 (mixed DD ≈ 3× f64 cost; Mercury 8.4 mm / 40 yr).
parent: NUM-006
related: [NUM-002, NUM-008, NUM-024]
notes: >-
  Derived-here extrapolation (UNVERIFIED): pure t^(3/2) f64 error growth gives
  ~0.3 km at 10³ yr and ~3×10² km at 10⁵ yr, which is why this mode exists for
  DE reproduction.
```

### NUM-008 — Geocentric Moon and Taylor-expanded tidal acceleration

```yaml
id: NUM-008
title: "Moon integrated geocentrically with ≥4-term Taylor-expanded differential acceleration"
status: draft
criticality: high
verification: test
statement: >-
  The Moon SHALL be integrated geocentrically (the Earth–Moon vector is a
  state variable), using the Taylor-expanded differential third-body
  acceleration with at least 4 terms, and with enough terms that the series
  truncation stays below f64 round-off of the tidal term in the expansion
  actually used.
acceptance: >-
  Lunar round-off ≤ 2 mm over 40 yr in NUM-007 mode. In FerroAstro's
  q-formulation, F(q) = (1 + q)^(−3/2) − 1 = Σ c_k q^k with
  q = ρ·(ρ − 2d)/d², the default series (12 terms) agrees with a
  double-double direct difference to ≤ 4 ε of the tidal term in every tested
  geometry (vector NBODY-MOON-TAYLOR-VS-DD-ULPS).
source: >-
  docs/strategy/journal/04-numerical-methods.md §2 item 2 and NUM-008.
parent: NUM-007
related: [PHY-014]
notes: >-
  |r_M − r_E| is ~400× smaller than barycentric vectors [V]; DE, EPM and INPOP
  all integrate the Moon geocentrically. ACCEPTANCE TIGHTENED 2026-10-20
  (build-evidence sync), because 4 terms are not enough in the q-formulation.
  Evidence (WP12, m3-newtonian-nbody, crates/ferroastro-forces/src/nbody/tests.rs::geocentric_moon_expansion_matches_double_double_direct_difference):
  12 terms reach 0.568 ε of the tidal term (worst of 4 geometries) against
  the 4 ε bound, while 4 terms leave up to 6.4e6 ε for a Sun-aligned geometry
  (q = −5.1e-3; 0.45 ε at q = 1.5e-4). That 4 terms suffice for the 2 mm /
  40 yr target in the expansion Subbotin et al. 2023 use is not contradicted
  (periodic errors of that size stay sub-mm) but needs a source check (WP12
  deviation 6). FerroAstro enforces a minimum of 4 terms and switches to the
  closed form above |q| = 0.05, which the planets never reach. Geocentric vs
  barycentric Moon (crates/ferroastro-forces/tests/nbody_moon_formulations.rs,
  10 yr): the two formulations agree to 7.2e-13 km in double-double, and the
  geocentric form reduces f64 round-off of Moon − Earth by a factor of 148.9.
  The 2 mm / 40 yr acceptance needs NUM-007 mode, which is not built yet.
```

### NUM-009 — Body tiering

```yaml
id: NUM-009
title: "Body tiering: EIH 1PN for all bodies; Newtonian Minor from Majors only; Ring fixed masses"
status: draft
criticality: medium
verification: test
statement: >-
  Body tiering SHALL be a first-class model setting for the Newtonian
  interactions: Major bodies interact mutually; Minor bodies feel Newtonian
  forces from the Majors only and do not interact with each other; Ring
  bodies are fixed point masses. When EIH is on, the 1PN EIH acceleration
  (DE440 Eq. 27 minus its Newtonian part) SHALL be evaluated for every
  moving body, Major and Minor (the Sun, planets, the Moon, asteroids and
  KBOs), each with its own 1PN terms. The 1PN sums run over the tiered
  interaction graph: Major–Major, Major–Minor, Major–Ring and Minor–Ring,
  with Ring masses as sources only (v = a = 0); a Minor body does not feel
  1PN terms from other Minor bodies. (Amended 2026-11-12 to match the
  maintainer's tier rules of 2026-11-11; it previously read "with the sums
  over all bodies; tiering does not restrict the 1PN terms".)
  The above is the default EIH scope (scenario eih_scope = "all", matching
  DE440). A scenario MAY instead select the source-specific scope
  eih_scope = "majors" (EPM2021, Subbotin et al. 2023): the 1PN EIH
  acceleration is then evaluated for the Major bodies only, with the 1PN
  sums, U and the right-hand-side a_j over the Major bodies; Minor and Ring
  bodies stay Newtonian. The scope SHALL be recorded in every run's model
  provenance. (Amended 2026-11-13: the statement previously admitted only
  the "all" scope, so the "majors" mode added on M5 was described only in
  the notes; maintainer decision 2026-11-13, NUM-020 row 12 re-check.)
acceptance: >-
  With the DE440 asteroid set as Minor bodies and EIH evaluated for every
  moving body, the run costs < 5× the same tiered run without EIH, and the
  tiered run costs < 1× the all-mutual run. The ratio to the 16-Major-body
  run is measured and reported. (Maintainer decision 2026-11-11, replacing
  "< 2× the 16-Major-body run", which no run with asteroids can meet.)
source: >-
  docs/strategy/journal/04-numerical-methods.md §5 and NUM-009; Subbotin et al.
  2023; Folkner et al. 2014, IPN PR 42-196.
parent: null
related: [NUM-024, PHY-014]
notes: >-
  EIH SCOPE (maintainer sign-off 2026-10-21, Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280;
  ruling on #13, https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/13#issuecomment-6306750993).
  DE430 p. 12 states "The summation is over all bodies: Sun, Moon, planets
  and asteroids" and DE440 p. 5 "the summations are over all bodies"; the
  maintainer chose "Match DE440: all bodies". This supersedes the earlier
  "Major = EIH, Minor = Newtonian from Majors only" reading of this
  requirement (and the Majors-only EIH on m4-eih): the 1PN EIH acceleration
  is evaluated for every moving body with the sums over all bodies, and the
  asteroids and KBOs receive their own 1PN terms. Tiering continues to
  govern the Newtonian part only (no Minor–Minor Newtonian interaction). Not
  decided by the sign-off, to be recorded in WP22: (a) whether the 1PN sums
  for a Minor receiver include other Minor sources, whose Newtonian pull the
  tiered model omits ("all bodies" read literally includes them); (b)
  whether the fixed Ring masses enter the 1PN sums as sources (they receive
  no acceleration). The < 2× cost bound was set for Majors-only EIH; with
  EIH evaluated for all bodies the ratio MUST be re-measured. The bound is
  not changed here.
  Tiering costs < 1 cm (planets) / < 1 mm (Moon) over 40 yr [V]. Interaction
  count 16×343 + 120 ≈ 5.6×10³ versus ~6.4×10⁴ (derived here). EIH cost per pair
  ~3–5× Newtonian is UNVERIFIED.
  BUILD EVIDENCE (sync 2026-10-20; WP11, WP12, WP15 on m3-newtonian-nbody).
  (1) Scope of the 2× bound: the EIH-only sentence above makes explicit what
  the statement already implies; it is recorded with its evidence because it
  stops a Newtonian-Major measurement from counting as a failure. Measured
  with Newtonian Majors (crates/ferroastro-forces/tests/nightly_num009_tier_cost.rs::nightly_num009_tiered_minor_bodies_cost, 10 yr
  from JDEPOC, median of 5): tiered/16-Major = 28.2 (reviewer re-run 28.5),
  as predicted from the pair count (≈ 46× for the forces), while tiered /
  all-mutual = 0.117 (< 1, asserted). The vector NUM009-TIER-COST-RATIO
  carries blocked_by = "OI-42" and is non-gating until EIH Majors exist
  (WP19; OI-42 holds the EIH cost estimate). (2) "16 Majors" is read as the
  11 DE440 major bodies (Sun, Mercury, Venus, Earth, Moon, Mars–Pluto system
  barycentres) plus the 5 header asteroids with the largest GMs (1 Ceres,
  4 Vesta, 2 Pallas, 10 Hygiea, 511 Davida), leaving 338 Minor bodies; the
  acceptance's "343 Minor" would count those 5 twice (WP15 deviation 6;
  Subbotin et al. 2023 should be checked for their 16, OI-78). (3) header.440
  has 409 MA entries: 343 numbered asteroids (MAnnnn, nnnn < 8000, NAIF
  2 000 000 + nnnn) and 66 others, MA8001–MA8030 (30 KBO masses, 3 of them
  identified) and MA8201–MA8236 (36 equal ring masses) (WP11, WP15;
  crates/ferroastro-system/tests/ref002_header_initial_conditions.rs). (4)
  Minor bodies act on the Majors: MinorFromMajors applies the reaction of
  each Minor body on the Majors by default (MinorReaction::On,
  configurable), because N-AST (PHY-019) is the asteroids' pull on Mercury;
  that DE440 does the same was not checked against the paper (WP11 review,
  WP12 deviation 2; OI-78). (5) Ring bodies are frozen (zero acceleration),
  so the moving bodies' momentum is not conserved in their presence (WP12
  deviation 7). Tests: crates/ferroastro-forces/src/nbody/tests.rs::tiers_follow_num009; crates/ferroastro-propagate/tests/scenario_runs.rs::small_body_gms_equal_their_header_values_bitwise and
  small_bodies_carry_their_gm_and_conserve_total_momentum.
  MAINTAINER DECISIONS 2026-11-11 (WP22 review, #17): (1) the cost acceptance
  above (WP22 measured EIH over the tiered run 3.37×, tiered over all-mutual
  0.117×, and 31.4× against the 16-Major run, reported). (2) With EIH, Minor
  bodies feel 1PN terms from Major and Ring sources but not from other Minor
  bodies; Ring masses are 1PN sources only (v = a = 0) and receive nothing.
  (3) MinorReaction::Off also switches off the Lense–Thirring reaction that
  Minor bodies send to the Sun (fixed in wp22-eih-all-bodies, 15615ca).
  SOURCE-SPECIFIC TIERING (maintainer decision 2026-11-12, #18 review
  WP25-4/5): tiering accuracy depends on the reference ephemeris. With
  Subbotin et al. 2023's EPM2021 tiering (16 Majors including (1) Ceres,
  (2) Pallas, (4) Vesta, (7) Iris, (324) Bamberga; scenario
  eih_scope = "majors"), tiering costs < 1 cm (planets) and < 1 mm (Moon)
  over 40 yr for their body set. For the DE440 set (eih_scope = "all", D1)
  FerroAstro measures Mars 2.2 cm (WP25 N4), reported.
  EIH_SCOPE = "majors" OPEN POINTS (NUM-020 row 12 re-check, 2026-11-13):
  (1) Under MinorReaction::On the Majors are integrated with the Minor
  bodies' Newtonian reaction included, but the 1PN right-hand side uses a
  Majors-only Newtonian a_j. The mismatch is O(GM_ast/c²). Recorded as a
  known deviation until it is confirmed against EPM2021's practice.
  (2) The reading of Subbotin et al. 2023 is still owed (human, against the
  typeset page): that EPM2021 (a) evaluates the 1PN terms for its 16 Majors
  only, (b) sums U and a_j over those 16 only, and (c) uses the 16 named
  above (OI-78). Until then the "majors" scope is checked against its own
  documentation only (crates/ferroastro-eih/tests/eih_scope.rs, 3 tests),
  not against EPM2021, and NUM-020 row 12 stays unsigned for it.
```

### NUM-010 — Dense output and perihelion event location

```yaml
id: NUM-010
title: "Dense output at integrator order and event location for r·v = 0"
status: draft
criticality: high
verification: test
statement: >-
  Each integrator SHALL provide dense output (a continuous interpolant at
  integrator order) and event location for r·v = 0 (heliocentric perihelion).
acceptance: >-
  Perihelion events are located to ≤ 10⁻⁶ s; on a Kepler orbit the perihelion
  times match the analytic values to round-off. The 10⁻⁶ s bound is the
  location error (the located time against the integrated trajectory's own
  r·v root), not the accumulated drift from the analytic times. "To
  round-off" is backend-dependent: it is asserted in double-double, where
  round-off is negligible, against the same 10⁻⁶ s; the f64 drift from the
  analytic times is reported.
source: >-
  docs/strategy/journal/04-numerical-methods.md §3.2 and NUM-010.
parent: null
related: [NUM-011]
notes: >-
  Reading recorded 2026-10-20 (build-evidence sync; WP7 item 10). It states
  which error each bound applies to and loosens no number. Evidence on
  m3-newtonian-nbody, crates/ferroastro-integrators/tests/num010_dense_events.rs (Keplerian Mercury-like orbit, 100 orbits): f64
  dense-output location error 1.69e-12 s (NUM010-EVENT-LOCATION, 1e-6 s);
  double-double event times vs analytic P/2 + kP 1.16e-15 s
  (NUM010-KEPLER-PERIHELION-TIMES, 1e-6 s); f64 vs analytic 2.18e-11 s,
  reported. N-body mode (WP13, crates/ferroastro-propagate/tests/scenario_runs.rs::nbody_perihelion_events_match_analytic_kepler_times,
  Sun + Mercury, 100 yr, 416 passages): 1.287e-5 s against analytic times
  (NUM010-NBODY-PERIHELION-VS-KEPLER, 1e-4 s PROVISIONAL, which covers the
  accumulated phase round-off over 415 orbits) and a location residual of
  2.38e-7 s (NUM010-NBODY-EVENT-LOCATION, 1e-6 s; this metric sits on the f64
  recomputation floor of r·v, the true bracket is ~1e-11 s). Event location
  is Illinois regula falsi on the last step's collocation polynomial
  (Ias15::locate_event); dense output is opt-in (Ias15Config::dense_output).
```

### NUM-011 — Park2017 precession estimator (canonical observable)

```yaml
id: NUM-011
title: "Precession estimator Park2017: mean-orbit frame, perihelion passages, quadratic + periodic LSQ fit"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide the "Park2017" precession estimator: a mean-orbit
  frame with configurable pole (default RA 280.9876°, Dec 61.4481°, ICRF),
  perihelion directions at each perihelion passage projected onto that plane,
  and a least-squares fit of B + ϖ̇t + Qt² + Σ(Sᵢ sin νᵢt + Cᵢ cos νᵢt) with
  user-supplied or FFT-derived frequencies. It SHALL report both the formal
  and the jack-knife σ of ϖ̇. It is the canonical observable for every absolute
  rate FerroAstro reports.
acceptance: >-
  For a DE440-class model over 1000–3000 CE the estimator returns
  575.31 ± 0.01 ″/cy, with both σ values reported.
source: >-
  docs/strategy/journal/04-numerical-methods.md §3.1 and NUM-011; Park et al.
  2017, AJ 153, 121 (2000-yr span, epoch 2000-01-01, 14 periodic terms with
  amplitude ≥ 0.5″).
parent: null
related: [PHY-012, PHY-013, PHY-014, CI-009, NUM-010, NUM-012]
notes: >-
  PHY-014 (±0.005) is authoritative for the physics acceptance of 575.31;
  ±0.01 here is the estimator-level criterion. CI-009 (Journal #3) specified an
  LRL-vector-longitude estimator for cross-tool comparison; per the Journal #4
  lead review this estimator is canonical and LRL is a secondary estimator
  (NUM-012). The slope-bias constant (~A·P/T² for an unmodelled sinusoid) is
  UNVERIFIED. Achievable precision (~10⁻³ ″/cy total) is a derived, UNVERIFIED
  estimate.
  BUILD EVIDENCE AND OPEN DECISIONS (sync 2026-10-20; WP5, WP6, WP14 on
  m3-newtonian-nbody). The acceptance is met on DE441 via JPL Horizons
  (ferroastro-precession park2017; data_park17_rate_from_horizons_de441_mean_orbit):
  575.309163 ″/cy, formal σ 0.00083, jack-knife σ 0.00153, against
  575.31 ± 0.01; an independent Python estimator in the progress review after
  WP5 got 575.309174. Two points are recorded as an open decision (OI-74)
  rather than settled, because the evidence does not settle them. (a) Scope
  of "canonical for every absolute rate": WP5 delivered the estimator but not
  that clause. The single-body rungs still report the initial-orbit-plane
  passage estimator (WP4), and the WP6 cross-estimator table shows passages
  and Park2017 agree to ≤ 2e-8 ″/cy on those rungs, so the gap is one of
  labelling, not of value; the N-body differential runs (WP14 onward) do use
  Park2017. Whether to make every rung report Park2017, or restrict
  "canonical" to N-body and absolute rates, is for a maintainer. (b)
  Heliocentric versus barycentric passages: FerroAstro uses heliocentric
  passages (Mercury − Sun; Horizons centre 500@10), as PHY-016 specifies, but
  Park 2017 does not say which it used (WP5 "Centre"; kept for humans in
  every progress review since). Also unresolved and reported, not asserted:
  Park17 Table 2 amplitudes are not reproduced, because once-per-orbit
  sampling aliases k·n_M + j·n_P pairs; the rate is orthogonal to them (11
  FFT-derived terms give the same ϖ̇ to 1e-5 ″/cy) (WP5). Since 2026-12-23
  the frequency search's FFT is ferro-fidelity-fft (ferro-fidelity ADR-0015,
  ROADMAP 8.5; founder decision 2026-12-21, "Yes, switch"), replacing the
  private radix-2 transform. Its bins differ from the old ones by rounding
  only (about 5e-13 relative at 2^16 points, the old recurrence twiddles'
  drift), and the search's output is bit-identical: the synthetic NUM-011
  case, pinned by PARK17-SYNTH-FFT-FREQUENCY, and all 11 frequencies of the
  DE441 data run, measured once, locally, at this change (data tier;
  ADR-0017 amendment). The FFT spectrum itself is not pinned: a forward
  versus inverse transform of real input and a constant scale of the power
  leave the search's argmax unchanged (equivalent mutants, review of #101).
```

### NUM-012 — Alternative estimators with labelled definitions

```yaml
id: NUM-012
title: "Alternative estimators: osculating ϖ, LRL-vector angle"
status: verified
criticality: medium
verification: test
statement: >-
  FerroAstro SHALL provide alternative precession estimators (osculating
  ϖ = Ω + ω, Laplace–Runge–Lenz vector angle). Every estimator output SHALL
  label its definition, frame and span.
acceptance: >-
  A test rejects estimator output lacking definition, frame or span labels. The
  docs report the cross-estimator spread for the Mercury ladder.
source: >-
  docs/strategy/journal/04-numerical-methods.md §3.2 and NUM-012; Pogossian
  2022, CeMDA, doi:10.1007/s10569-022-10085-5.
parent: null
related: [PHY-015, CI-009, NUM-011]
notes: >-
  A 1PN-corrected LRL vector form is UNVERIFIED. Osculating elements from
  harmonic-coordinate states carry ~5 mas periodic terms under 1PN (derived
  here).
  AMENDED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d): the per-orbit mean-ellipse estimator is dropped from the
  statement and the title. It was never built (IMPLEMENTATION-NOTES WP6, "Not
  delivered"). The implemented estimators stay: the LRL eccentricity-vector
  longitude (ferroastro-precession `lrl`), which is the osculating ϖ in the
  initial orbit plane; the osculating Ω + ω ("dog-leg") longitude definition
  of the Park2017 estimator (`LongitudeDefinition::DogLeg`); perihelion
  passages (`passages`); and the canonical Park2017 estimator (NUM-011). The
  acceptance is unchanged. VERIFIED 2026-11-22 (same decision). Evidence.
  Labels:
  crates/ferroastro-precession/src/report.rs::reports_without_any_metadata_field_are_rejected
  asserts that a report with a blank or missing frame, estimator (the
  definition), fit span, fit model, constants, gauge or epoch is refused
  (FA-E0602). Spread:
  crates/ferroastro-ladder/tests/num012_estimator_spread.rs::single_body_estimators_agree
  asserts vector NUM012-ESTIMATOR-SPREAD (max − min over four estimators, at
  most 1e-4 ″/cy) for rungs SR-a, SR-b/harmonic, GR-SCHW, J2 and LT. Both
  passed in `ci` run 45030787159 (push to main at e86984d, 2026-11-22; job
  `rust`, FA_REQUIRE_DATA=1). The spread table is in
  docs/validation/num012-estimator-spread.md (re-measured 2026-11-22 with the
  code of main at e86984d; largest spread 1.77e-5 ″/cy, GR-SCHW). SCOPE OF
  THE REPORT: the page and the test cover those five rungs. The other three
  single-body rungs (SR-b/areal, J2-DE440, J2-INCL) and every N-body rung
  are not reported, and the dog-leg definition is not a column of the table.
  DECISION (maintainer, 2026-11-23; decision record: issue
  #70): NUM-012 stays `verified` with this limit stated: the
  validation page covers five of the eight single-body rungs, not all.
  OI-81 qualifies this requirement: extend the page to every single-body
  rung. OI-40 (the 1PN-corrected LRL form, first sentence of these notes)
  and OI-68 stay open; they also qualify it.
```

### NUM-013 — Differential-run harness

```yaml
id: NUM-013
title: "Differential-run harness: identical ICs, rung toggled, Δϖ̇ with decomposition"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide a differential-run harness that runs identical
  initial conditions with one rung toggled and outputs Δϖ̇ with a per-body and
  interaction-term decomposition.
acceptance: >-
  Split by rung type (maintainer decision 2026-10-14, Journal #8):
  (a) isolated single-body terms (Sun + Mercury only: GR 42.98 ″/cy, J₂
  0.0286 ″/cy at J₂ = 2.25×10⁻⁷, LT −0.0020 ″/cy) agree with the analytic
  formulas within 10⁻⁴ ″/cy; (b) N-body differential contributions follow
  PHY-012's "report both" protocol (ADR-0014, confirmed 2026-10-21): the harness
  computes P-remove (full system minus full system without X) and P-add
  (Sun + Mercury + X minus Sun + Mercury), Newtonian, from identical initial
  conditions; the P-remove values agree with the Park 2017 Table 3 values
  within ±0.005 ″/cy (asserted), the P-add values are reported, and
  interaction cross terms are reported separately with their sign
  convention labelled.
source: >-
  docs/strategy/journal/04-numerical-methods.md §3.2 and NUM-013.
parent: null
related: [PHY-005, PHY-010, PHY-011, PHY-012, PHY-019, CI-009]
notes: >-
  OVERLAP with PHY-012/PHY-005/PHY-010/PHY-011: the PHY- requirements are
  authoritative for the expected values and ladder tolerances; NUM-013 is
  authoritative for the harness mechanics. The 10⁻⁴ ″/cy target is tighter than
  the PHY tolerances (GR ±0.001, J2 ±0.0005, LT ±0.0002). Journal #4 R4 notes
  that in an N-body run, planet-interaction residuals in the GR differential
  are ≲ 10⁻² ″/cy, so 10⁻⁴ is achievable only when the comparison isolates the
  single-body term (e.g. Sun + Mercury only). The split acceptance above is the
  provisional resolution; OI-70 stays open until a maintainer confirms it. The
  comparison basis SHALL be documented. OI-38 CLOSED 2026-10-21: the
  maintainer confirmed P-remove against the Park 2017 text (Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280;
  Park 2017 §4 p. 5; ADR-0014 Confirmation 2026-10-21). Part (b)'s P-remove
  assertion is no longer provisional once the provisional field is removed
  from the Park rows in the same PR (#13). Before the confirmation part (b)
  was ill-posed without a fixed protocol, because cross terms (up to
  0.0411 ″/cy) exceed the tolerance (PHY-012 notes).
  PART (b) PROTOCOL, 2026-10-20 (maintainer decision; ADR-0014): part (b) is
  no longer blocked on OI-38. P-remove is asserted and P-add reported; this
  was chosen after the WP14/WP17 results were known (P-add, the
  pre-registered protocol, missed 4 of 7 rows by 0.019–0.043 ″/cy; P-remove
  passes all 7 within 0.0007 ″/cy; four tools agree on P-add Venus to
  2e-8 ″/cy). The assertion was PROVISIONAL, with a revert to P-add if a
  maintainer reading of the Park 2017 text said P-add; the reading of
  2026-10-21 confirmed P-remove, so the revert is not triggered. The choice
  remains post hoc in its order, and P-add misses stay reported as
  information. Full evidence and values are in the PHY-012
  notes. Cross-term sign: the harness's cross term is the inclusion–exclusion
  second difference; Park17's pair rows are the joint removal minus the two
  single removals, i.e. its negative, and match P-remove's to ≤ 1.2e-4 ″/cy
  in all six pairs (progress review after WP18, R1, post hoc). Reports SHALL
  label which convention a cross-term column uses. MAINTAINER DECISIONS
  2026-10-21 and 2026-11-08 (#13): the six P-remove cross terms are also
  ASSERTED against Park17's pair rows in Park's sign convention at
  ±5e-4 ″/cy (PARK17-T3-X-* vectors, golden-change); P-add cross terms stay
  reported. BUILD EVIDENCE for the
  harness (m3-newtonian-nbody): ferroastro-diffrun (WP14) checks identical
  per-body IC records and one shared IC hash before any run (FA-E1401 on a
  one-ulp tamper), runs long legs in checkpointed segments (CI-010), and
  combines rates by exact signed sums (crates/ferroastro-diffrun/tests/harness.rs). Part (a): crates/ferroastro-ladder/tests/num013_isolation.rs (WP6; GR
  −6.6e-6, J2 +2.7e-9, LT −6.3e-9 ″/cy at J2 = 2.25e-7, equatorial) and the
  scenario path crates/ferroastro-diffrun/tests/num013a_scenario.rs (WP14;
  DE440 J2, real geometry; GR −1.233e-5, J2 +3.6e-8, LT −2.7e-9 ″/cy), all
  within 10⁻⁴.
```

### NUM-014 — Frame utilities, inertial default

```yaml
id: NUM-014
title: "Frame utilities (ICRF, J2000 ecliptic, mean-orbit, optional ecliptic of date); inertial default"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide frame utilities for ICRF, J2000 ecliptic, the
  Mercury mean-orbit frame and an optional ecliptic of date with IAU 2006
  precession. The default reported rate SHALL be inertial (ICRF-fixed).
acceptance: >-
  The ecliptic-of-date result minus the inertial result ≈ p_A, with both
  measured in the same reference plane. The default output frame is inertial.
  The reference plane is the fixed IAU 2006 mean ecliptic of J2000: the
  inertial longitude is measured from that plane's fixed x-axis, and the
  ecliptic-of-date longitude from the projection of the IAU 2006 equinox of
  date onto it, after rotating the state into the ecliptic of date. The
  fitted rate difference agrees with the linear-fit slope of p_A(t) from an
  ERFA-derived p06e at the same epochs within 1e-3 ″/cy, and with the slope
  of the exact projected-equinox longitude predicted from p06e's π_A, Π_A
  and p_A within 1e-5 ″/cy.
source: >-
  docs/strategy/journal/04-numerical-methods.md §3.1 and NUM-014.
parent: null
related: [PHY-015, PHY-017]
notes: >-
  No numeric tolerance was given in the journal. Journal #1 warns that 575.31
  (Mercury mean-orbit plane) + p_A does not reproduce an equinox-referred
  value, so this check must not mix planes. PLANE AND TOLERANCES named
  2026-10-20 (build-evidence sync; WP9 items 1 and 7). The earlier text left
  both open, so this adds precision and loosens nothing. Evidence on
  m3-newtonian-nbody: crates/ferroastro-ladder/tests/num014_ecliptic_of_date.rs
  (offline, SW92 ICs at J2000, 831 passages: difference − p_A slope
  +5.68e-4, difference − exact geometry +8.6e-7 ″/cy; data tier, header.440
  ICs at JDEPOC: +4.431e-4 and +8.42e-7), vectors NUM014-RATE-DIFF-VS-PA
  (1e-3, the WP9 brief's number) and NUM014-RATE-DIFF-VS-GEOMETRY (1e-5,
  ERFA's documented 1 µas agreement of the P03 parameterisations). The 1e-3
  check passes with only ~2× margin, because the moving ecliptic adds a
  second-order projection term ≈ (π_A²/4)·sin 2(Π_A + p_A); the 1e-5
  geometry check carries the discriminating power (a +1e-4 ″/cy mutant of
  the p_A coefficient fails it but passes the 1e-3 check). The expected
  values were computed with pyerfa before the Rust run (non-blind; WP9 item
  2). With this plane the difference depends on Mercury's orbit only through
  the passage epochs, so it tests frames, not dynamics (WP9 review). Measured
  in the moving ecliptic itself (dog-leg) the difference would be off by
  ~2 ″/cy. p_A SOURCE: the check uses ferroastro-erfa's port of ERFA p06e,
  verified against ERFA's t_erfa_c reference values and pyerfa 2.0.1.5
  goldens (bitwise in f64), never the OI-02 snippet value, so OI-02 no
  longer blocks this requirement; it still blocks PHY-017. Not covered:
  velocities rotated into the ecliptic of date omit the frame-rotation term
  (≈ 1e-5 relative; this check uses positions only). The JPL/NAIF
  EclipticJ2000 frame (ECLIPJ2000, no frame bias) is 0.041″ (pole) from the
  IAU 2006 J2000 ecliptic used here and must not be mixed with it.
```

### NUM-015 — Analytic test oracles

```yaml
id: NUM-015
title: "Analytic oracles: J₂ (planar and inclined), SR exact, PPN 1PN, Lense–Thirring"
status: implemented
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide analytic test oracles for: R1 solar J₂ (planar and
  inclined); R2 SR exact 2π[(1−μ²/c²h²)^(−1/2) − 1]; R3
  (2+2γ−β)/3 · 6πμ/(c²p); R3b Lense–Thirring.
acceptance: >-
  Single-body numerical per-orbit advance, averaged over 10³ orbits, matches
  each analytic value to within max(10⁻⁶ relative, 10⁻⁷ ″/cy absolute), or the
  term's effect is measured by differential runs with and without the term from
  identical initial conditions and matched at the same tolerance. The planar R1
  J₂ and R3b LT oracles are used only in strictly equatorial geometry (orbit in
  the solar equatorial plane); otherwise the inclined formula is the oracle.
  BLOCKED by OI-35 (R3b form) and OI-37 (inclined J₂ citation).
source: >-
  docs/strategy/journal/04-numerical-methods.md §4 and NUM-015.
parent: ORG-002
related: [PHY-004, PHY-006, PHY-007, PHY-010, PHY-011, REF-010]
notes: >-
  Inclined J₂ rates ω̇ = 3nJ₂R²/(4p²)(5cos²i − 1), Ω̇ = −3nJ₂R²/(2p²) cos i are
  standard but the citation is UNVERIFIED. R3 form matches IERS Conventions 2010
  Ch. 10 (equation number UNVERIFIED). R3b typography versus DE440 UNVERIFIED.
  Journal #5's example (≥100 orbits, 10⁻⁶ relative) is superseded by this
  requirement's 10³-orbit average. Tolerance revised 2026-10-14 (red-team
  review, Journal #9): 10⁻⁶ relative alone is unreachable for the small terms.
  The LT advance is ~2.4×10⁻¹¹ rad/orbit, so 10⁻⁶ relative needs ω pinned to
  ~2.4×10⁻¹⁴ rad, while f64 Brouwer round-off after ~10⁵ steps is
  ~ε√N/e ≈ 1.7×10⁻¹³ rad. Mercury is ~3.4° from the solar equator, so the
  planar J₂ formula is off by ~0.5% (0.02846 vs 0.02860 ″/cy) unless the test
  geometry is strictly equatorial.
  μ IN THE ORACLES (sync 2026-10-20; WP11, WP13): the per-orbit oracles use
  the μ of the integrated dynamics (GM☉ for the test particle); the mean
  motion that converts them to ″/cy is a separate choice, currently
  n = √((GM☉ + GM☿)/a³) in ferroastro-analytic and ferroastro-ladder
  (RATE_CONVENTION, WP13 F5) but GM☉ in the WP14 scenario harness check. The
  maintainer decided on 2026-10-21 (OI-77 closed) that n = √((GM☉ + GM☿)/a³)
  is used for every ″/cy conversion (details in PHY-004 notes). The
  per-orbit comparison this acceptance makes does not depend on n. OI-35
  (R3b): evidence available, pending human sign-off (PHY-011 notes); R3b
  matched Park 2017 Eq. 2 to 1.25e-6 relative in equatorial geometry at WP4
  (a measured deviation of 2.9e-17 rad/orbit, which passed only through the
  absolute floor) and 7.7e-8 in the real geometry. ABSOLUTE FLOOR (issue
  #36; docs/validation/num015-floor-analysis.md): the 10⁻⁷ ″/cy of the
  acceptance is applied per orbit as 1.17×10⁻¹⁵ rad/orbit (10⁻⁷ ″/cy at
  415.2 orbits/cy, rounded up; vector NUM015-ABS-FLOOR). It is 3.5×10⁻⁶ of
  the J₂ and 5×10⁻⁵ of the LT per-orbit advance, and about 30× the f64
  estimator noise (1σ ≈ 3–4×10⁻¹⁷ rad/orbit over 10³ orbits, set by f64
  passage-time rounding). Whether LT passes 10⁻⁶ relative in f64 is noise
  (2.3e-7 to 2.9e-6 across 250–2000 orbits), so the floor is needed. In
  double-double every rung passes 10⁻⁶ relative directly (≤1.4e-10).
  STATUS 2026-11-22: implemented, NOT verified (maintainer decision of
  2026-11-22 to move M2's key requirements to verified, applied as far as the
  rules allow; decision record: issue #70). The oracles exist
  in crates/ferroastro-analytic/src/advance.rs
  and the per-orbit check (`check_num015`: 10⁻⁶ relative or the 1.17×10⁻¹⁵
  rad/orbit floor, 10³ orbits) is asserted for every single-body rung in
  crates/ferroastro-ladder/tests/phy005_gr_schw.rs, phy006_ppn_scaling.rs,
  phy007_sr_a.rs, phy008_sr_b.rs, phy010_j2.rs and phy011_lt.rs, all of which
  passed in `ci` run 45030787159 (push to main at e86984d, 2026-11-22). What
  blocks `verified`: OI-37 is open and blocks the inclined J₂ oracle, as the
  acceptance says. The inclined test
  (phy010_j2.rs::j2_numerical_matches_park17_eq3_for_inclined_orbit) uses Park
  et al. 2017 Eq. 3, the in-plane rate, which IMPLEMENTATION-NOTES WP4 records
  as read in the PDF, while
  crates/ferroastro-diffrun/tests/num019_isolation.rs (WP20) treats the same
  formula as "OI-37, not an oracle". Whether Park17 Eq. 3 closes OI-37 for the
  combination this requirement uses is a maintainer ruling; it has not been
  made. OI-35 is closed (2026-10-21), so the acceptance's "BLOCKED by OI-35"
  and the "pending human sign-off" sentence above are out of date; the
  acceptance text was left as it is. OI-36 qualifies.
```

### NUM-016 — SR rung documents its Hamiltonian

```yaml
id: NUM-016
title: "SR rung documents H = γmc² − μm/r and the model dependence of the SR fraction"
status: verified
criticality: medium
verification: inspection
statement: >-
  The SR rung SHALL document its Hamiltonian H = γmc² − μm/r and SHALL state
  that other SR couplings give different fractions of GR (e.g. 1/3).
acceptance: >-
  Documentation review finds the Hamiltonian and the model-dependence
  statement in the SR rung docs and example.
source: >-
  docs/strategy/journal/04-numerical-methods.md §4 R2 and NUM-016; Lemmon &
  Mondragon, arXiv:1012.5438.
parent: ORG-002
related: [PHY-007]
notes: >-
  Attribution of the exact formula to Sommerfeld 1916 is UNVERIFIED.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Inspection record, 2026-11-22, main at e86984d (prepared by an agent for the
  maintainer's approval): the crate documentation of ferroastro-ladder
  (crates/ferroastro-ladder/src/lib.rs, module docs) names H = γmc² − μm/r and
  states that the 1/6 fraction belongs to that model and that other couplings
  of special relativity to Newtonian gravity give other fractions; the example
  crates/ferroastro-ladder/examples/phy007_sr_a.rs names the Hamiltonian and
  says the fraction belongs to this model only; ADR-0012 gives the examples
  1/3 and 0 (Lemmon & Mondragon v6; Trump & Schieve). In addition,
  phy007_sr_a.rs::sr_a_gives_one_sixth_of_gr and
  crates/ferroastro-cli/tests/cli_report.rs::single_body_report_lists_every_rung_with_gauge_and_metadata
  assert the Hamiltonian string in the rung output and in the CLI report (both
  passed in `ci` run 45030787159 (push to main at e86984d, 2026-11-22; job
  `rust`, FA_REQUIRE_DATA=1)). OI-07 stays open and qualifies this
  requirement.
```

### NUM-017 — 1PN gauge, time argument and units

```yaml
id: NUM-017
title: "All 1PN EOMs in PPN isotropic/harmonic gauge, TDB time, TDB-compatible GM"
status: verified
criticality: high
verification: test
statement: >-
  All 1PN equations of motion SHALL be written in PPN isotropic/harmonic
  gauge, with TDB as time argument and GM in TDB-compatible units. No
  standard-Schwarzschild-coordinate EOM SHALL be used except these labelled
  exemptions: (i) the exact-geodesic oracle; (ii) PHY-008's SR-b areal-gauge
  rung (35.817 ″/cy); (iii) PHY-009's D-term coefficient check, whose
  U(n·v)² term is the areal-gauge form. Exempt runs carry their gauge label in
  the output and are never production EOMs.
acceptance: >-
  The R5 → R3 limit test passes: with massless planets the EIH equations
  reduce to the Schwarzschild test-particle equations, checked symbolically and
  numerically.
source: >-
  docs/strategy/journal/04-numerical-methods.md §3.2, §4 R3/R5 and NUM-017.
parent: ORG-002
related: [NUM-018, NUM-020, PHY-005, PHY-008, PHY-009, PHY-014]
notes: >-
  The secular per-orbit precession is gauge-invariant at 1PN, but a, n and
  osculating elements are not. TCB/TDB rate difference L_B ≈ 1.55×10⁻⁸ is
  negligible for ″/cy.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence for the R5 → R3 limit. Numerical:
  crates/ferroastro-eih/tests/eih_checks.rs::eih_reduces_to_the_schwarzschild_test_particle_numerically
  asserts vectors EIH-R3-LIMIT-TOTAL-REL (1e-15) and
  EIH-R3-LIMIT-CORRECTION-REL (1e-13) at β = γ = 1 and at (1 + 10⁻³, 1 −
  10⁻³); it passed in `ci` run 45030787159 (push to main at e86984d,
  2026-11-22; job `rust`, FA_REQUIRE_DATA=1). Symbolic:
  tools/tests/test_eih_limit.py::test_eih_reduces_to_the_schwarzschild_test_particle_equations,
  with a negative control, passed in the `python` job of the same run. The
  gauge rule is guarded by
  crates/ferroastro-forces/src/central.rs::terms_of_different_relativistic_gauges_cannot_be_mixed.
  OI-33 is closed; OI-36 (IERS equation numbers) stays open and qualifies this
  requirement.
```

### NUM-018 — EIH implementation details

```yaml
id: NUM-018
title: "EIH with Newtonian r̈ⱼ on the RHS, optional fixed-point iteration, relativistic SSB"
status: draft
criticality: high
verification: test
statement: >-
  The EIH implementation SHALL use the Newtonian r̈ⱼ on the right-hand side by
  default, with an optional one-step fixed-point iteration to quantify the
  O(c⁻⁴) difference. In ephemeris mode, initial-condition barycentring SHALL
  use the relativistic SSB with μᵢ*: Σ μᵢ* rᵢ = 0 and the velocity condition
  Σ (μ̇ᵢ* rᵢ + μᵢ* vᵢ) = 0, which includes the time derivative of μᵢ*. This
  is REQUIRED for DE440 reproduction (ephemeris mode) and optional in other
  modes (for example differential runs that use the header.440 initial
  conditions unchanged).
acceptance: >-
  The iterated-minus-default difference is within the expected O(c⁻⁴)
  magnitude. In ephemeris mode with the relativistic SSB (including dμ*/dt),
  SSB drift is at the μm level in DD mode (Subbotin reports 2.6 μm / 40 yr).
source: >-
  docs/strategy/journal/04-numerical-methods.md §4 R5 and NUM-018; Park et al.
  2021 Eqs. 1–2; Folkner et al. 2014 (DE430, IPN PR 42-196) p. 12
  (Newtonian r̈ⱼ), Eqs. 2–4 and pp. 5–6; Subbotin et al. 2023 Eq. 5.
parent: NUM-017
related: [NUM-007, PHY-014]
notes: >-
  μ* TRANSCRIPTION (sync 2026-10-20; WP11, WP15 on m3-newtonian-nbody): the
  relativistic barycentre is implemented in ferroastro-system as
  μᵢ* = μᵢ [1 + vᵢ²/(2c²) − (1/(2c²)) Σⱼ≠ᵢ μⱼ/rᵢⱼ], with Σ μᵢ* rᵢ = 0. WP11
  wrote it from memory; the WP15 builder agent compared it with the printed
  Eq. 2 of Park et al. 2021 and found it equal. Tests pin the implementation
  to the transcription:
  crates/ferroastro-system/tests/ref002_header_initial_conditions.rs
  (μᵢ*/μᵢ − 1 = (vᵢ² − Uᵢ)/(2c²) to 8 ulp per body; Σμ*r 7.5e-12 km after two
  rebarycentring passes).
  SIGN-OFF 2026-10-21 (OI-75 closed; maintainer, Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280:
  "Include dμ*/dt; scope to ephemeris mode"). μᵢ* is confirmed against
  DE440 Eq. 2 (Park et al. 2021 p. 2, sha256 96c3945d…e8f0ee0; vᵢ is the
  barycentric speed, the sum is over all bodies with finite mass) and DE430
  Eq. 2 (Folkner et al. 2014 p. 4, sha256 76df7694…3ed196f). The source's
  "Park et al. 2021 Eqs. 1–2" is correct (Eq. 1 r_ssbc, Eq. 2 μ*); DE430
  numbers the same content Eqs. 2–4. DE440 states no velocity condition.
  The velocity condition is DE430 Eq. 3, P = d/dt[Σ μ* r] (p. 5), with
  V = P/𝓜 set to zero, equivalently Subbotin et al. 2023 Eq. 5,
  Σ (μ̇ᵢ* rᵢ + μᵢ* ṙᵢ) = 0 (arXiv:2304.04458v1 p. 5, sha256 e65d152a…).
  Neglecting dμ*/dt is not acceptable: DE430 pp. 5–6 state that DE405
  neglected the rate of change of μ* when computing the Sun's initial
  velocity and that its barycentre consequently moved by about
  0.5 m/century, about 10⁵ times this requirement's μm acceptance. The
  earlier text of these notes, which described Σ μᵢ* vᵢ = 0 with dμ*/dt
  neglected, is withdrawn; ferroastro-system's rebarycentre (μ* only in the
  velocity condition) does not comply in ephemeris mode.
  Scope: required in ephemeris mode, where DE440 is reproduced (NUM-007);
  optional elsewhere. Differential runs deliberately keep the header.440
  initial conditions unchanged, so that the two runs of a pair start
  identically (header.440 is already DE440-barycentric).
  BUILD EVIDENCE (m5-performance a8795f85, WP25 N3, IMPLEMENTATION-NOTES):
  ferroastro-eih relativistic_barycentre_with_rate implements the Eq. 5
  condition (mu_star_rate) and is selected by the scenario key
  initial_conditions.barycentre = "relativistic" (opt-in; default none). SSB
  drift over 40 yr: 2.92 µm in double-double (2.9173 µm; mixed 2.9243 µm;
  f64 0.405 mm), against Subbotin's 2.6 µm. This evidence is on a build
  branch and is cited here, not yet merged.
  BUILD EVIDENCE 2026-11-11 (wp22-eih-all-bodies): mu_star_rate and
  relativistic_barycentre_with_rate, with the opt-in key
  initial_conditions.barycentre = "relativistic" (ephemeris mode, per
  OI-75). E5 dμ*/dt 1.09e-9 against 1.1e-9 predicted; E6 barycentre drift
  5.4e-10 km per 10 yr with the full condition, 4.2e-5 km without dμ*/dt
  (0.42 m/century; DE430 reports ~0.5 m/century for DE405).
```

### NUM-019 — Solar J₂ reaction and Lense–Thirring for all bodies

```yaml
id: NUM-019
title: "Solar J₂ with reaction on the Sun; solar-spin LT on every non-Sun body, with γ-dependence"
status: verified
criticality: high
verification: test
statement: >-
  Solar J₂ SHALL include the reaction on the Sun (DE440 Eq. 29) and a
  configurable solar pole. The Lense–Thirring acceleration from the solar
  angular momentum (DE440 Eqs. 37–39, equivalently INPOP21a Eq. 1) SHALL be
  applied to every non-Sun body, Major and Minor, with its γ-dependence, and
  its reaction SHALL be applied to the Sun by default (configurable).
acceptance: >-
  Total linear momentum is conserved with J₂ on. J₂ and LT contributions match
  Park17 Table 3 (0.0286 ± 0.0011 and −0.0020 ± 0.0002 ″/cy).
source: >-
  docs/strategy/journal/04-numerical-methods.md §4 R1/R3b and NUM-019; Park et
  al. 2021 Eq. 29 and §3.4 Eqs. 37–39; INPOP21a (Fienga et al. 2021, Notes
  Sci. Tech. IMCCE S110) Eq. 1.
parent: null
related: [PHY-010, PHY-011, NUM-013]
notes: >-
  LT FORM (OI-35 closed 2026-10-21; maintainer, Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280:
  "Confirm; Sun reaction on; LT all bodies"). The Journal #4 R3b form,
  a_LT = (1+γ)GS/(c²r³)[3(r·ŝ)(r×v)/r² + v×ŝ] with S the total solar
  angular momentum and r, v heliocentric, equals DE440 §3.4 Eqs. 37–39
  (Park et al. 2021 p. 7, sha256 96c3945d…e8f0ee0) and INPOP21a Eq. 1 (p. 5,
  sha256 5fc3b729…a8d67fffb89a5), read from the typeset pages. DE440 does not
  define v; INPOP21a's heliocentric definition is used. Park et al. 2017
  Eq. 2 is the orbit-averaged in-plane rate of this acceleration, the
  analytic rate check of PHY-011, not a check of the form. Decisions: the
  Sun receives the reaction −Σ (GMᵢ/GM☉) a_LT,i (on, the default; Off is the
  literal DE440 reading, which states no reaction), consistent with this
  requirement's momentum acceptance; LT applies to all non-Sun bodies, Minor
  bodies included (DE440: "each body other than the Sun"). The build
  branch's SolarLenseThirring (m4-eih / m5-performance) applies LT to Major
  bodies only, so the Minor-body part is not yet met. A J₂ fitted without LT is biased LOW: the LT precession is
  negative, so the fit absorbs it by lowering J₂. INPOP (2.01→2.218×10⁻⁷ once
  LT is modelled) and DE430 2.11 < DE440 2.196×10⁻⁷ are consistent in sign
  only: the INPOP shift (9.4%) exceeds the ~7% LT share and the releases also
  differ in data and GM☉ (C5), so the full shift is not attributed to LT.
  Wording "LT for all bodies except the Sun" clarified 2026-10-14: it is the
  LT acceleration from solar angular momentum, applied to every non-Sun body.
  Journal #4's original "~7% too
  high" wording was corrected on 2026-10-14. Confirmation against the Park 2021
  text is pending (OI-50).
  BUILD EVIDENCE (sync 2026-10-20; WP9, WP12, WP13 on m3-newtonian-nbody).
  Pole: the default solar pole is the IAU WGCCRE 2015 pole (RA 286.13°,
  Dec 63.87°, from NAIF pck00011.tpc; PHY-010 notes) and is configurable;
  that DE440's J2 term uses this pole is UNVERIFIED (WP12 deviation 4).
  Reaction: SolarJ2WithReaction applies a_Sun = −Σ (μᵢ/μ_Sun) aᵢ
  (crates/ferroastro-forces/src/nbody/tests.rs::solar_j2_reaction_balances_momentum, |Σμa| = 0.100 ε Σμ|a| against 8);
  over 100 yr with Sun + 8 planets + Moon and J2 on, |ΔP|/Σμ|v| = 5.2e-16
  = 0.010 ε√N against 64 ε√N (WP12 check 1a). The form follows this
  requirement's citation and the momentum argument; Eq. 29's number and
  typography were not re-read in the paper (WP12 deviation 5). Bodies acted
  on: J2 acts on the Major bodies other than the Sun; whether DE440 applies
  solar J2 to the asteroids (Minor bodies) was not checked (WP12 deviation 3;
  OI-76). LT is implemented for the test-particle rungs only; N-body
  scenarios refuse lense_thirring with FA-E1201 until it is applied to every
  non-Sun body (WP13), so the LT half of this statement is not yet met
  (SUPERSEDED: this sentence described the 2026-10-20 build; see BUILD
  EVIDENCE 2026-11-11 below).
  Single-body J2/LT vs Park17 Table 3 in the real geometry: 0.0284524 and
  −0.0020148 ″/cy (WP4).
  BUILD EVIDENCE 2026-11-11 (wp22-eih-all-bodies): the "Minor-body part is
  not yet met" note above is superseded. SolarLenseThirring now acts on
  every moving non-Sun body, Minor included, and the Sun's reaction
  includes them unless MinorReaction is Off. Since OI-35 closed, the N-body
  LT row NUM019-NBODY-LT-CONTRIBUTION gates.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence. Momentum:
  crates/ferroastro-forces/tests/nbody_de440.rs::momentum_is_conserved_with_j2_and_runs_are_bitwise_reproducible
  (vector NBODY-MOMENTUM-ROUNDOFF-ULPS, 100 yr, J₂ on) and
  crates/ferroastro-forces/tests/nbody_lt_momentum.rs::momentum_is_conserved_with_solar_j2_and_lense_thirring.
  Contributions:
  crates/ferroastro-diffrun/tests/num019_isolation.rs::equatorial_nbody_j2_and_lt_match_their_analytic_rates
  asserts, in N-body mode (Sun + Mercury, both reactions on, equatorial
  geometry), that the J₂ and LT differentials are within 1e-4 ″/cy (vector
  NUM019-ISOLATION-NBODY-DIFF) of the printed 0.0286 and −0.00202, which puts
  them inside Park17's 0.0286 ± 0.0011 and −0.0020 ± 0.0002. LT on Minor
  bodies, the reaction switch and the γ-dependence:
  crates/ferroastro-forces/src/nbody/tests.rs::solar_lense_thirring_acts_on_minor_bodies,
  ::minor_reaction_off_switches_off_the_lt_reaction_of_minor_bodies and
  crates/ferroastro-propagate/tests/nbody_lt_gamma.rs::nbody_lense_thirring_uses_the_scenario_gamma.
  All of these passed in `ci` run 45030787159 (push to main at e86984d,
  2026-11-22; job `rust`, FA_REQUIRE_DATA=1). In the real solar-equator
  geometry,
  crates/ferroastro-ladder/tests/data_single_body.rs::data_j2_and_lt_rungs_in_real_solar_equator_geometry
  asserts vectors PARK17-J2-RATE and PARK17-LT-RATE (single body) and passed
  in the scheduled `ci` run 43900563234 (job `data`, main at 28d0fe0,
  2026-11-16). The full N-body contributions under EIH (+0.0284515 and
  −0.0020148 ″/cy, crates/ferroastro-diffrun/tests/nightly_num019.rs) are
  nightly tier, recorded in tests/vectors/m5-evidence.toml from a local run at
  d1ccbae; they are not CI evidence. Open and qualifying, not blocking: OI-50,
  OI-76 and issue #42.
  LIMITS OF THIS EVIDENCE (disclosed 2026-11-22). (1) The vector whose source
  text names this acceptance, NUM019-NBODY-LT-CONTRIBUTION (the LT
  contribution in the full N-body model under EIH, −0.0020 ± 0.0002), is
  asserted only by nightly_num019.rs. That test has never run in CI; its one
  recorded run is the local one above. The CI evidence for the contributions
  is therefore the two-body N-body run (Sun + Mercury) in equatorial
  geometry, and a data-tier single-body run that uses the test-particle force
  terms, not the N-body ones. (2) A data-tier test that cites this
  requirement contains a recorded failure:
  crates/ferroastro-propagate/tests/data_wp22_all_bodies_de440.rs::data_eih_all_bodies_with_small_bodies_ten_years_vs_de440_bsp
  (check E10; EIH for every body with solar J₂ and LT, against de440.bsp).
  Its pre-registered assertion, vector EIH-ALLBODY-SUN-IMPROVEMENT-MIN (the
  Sun's barycentric residual improves ≥ 2× with the small bodies), fails
  with a factor 0.573 (1.399 → 2.440 km); the test asserts instead the guard
  E10-KNOWN-FAILURE-SUN-BARY-FACTOR and the post-hoc E10b, and passed in that
  form in run 43900563234, whose log prints "FAILS as recorded". E10 is about
  the residual against de440.bsp, not about the acceptance text; the cause
  the test records is the E10 template's missing Pluto and DE440's 27
  unmodelled Kuiper-belt objects (IMPLEMENTATION-NOTES WP22 follow-up). (3)
  Issue #42 (Mercury against de440.bsp with
  LT and the asteroids) is open; issue #70 items 9 and 11 record the decisions
  on the approach and on the convention. (4) Eq. 29's number and
  typography were not re-read in the paper (WP12 deviation 5, above).
  DECISION (maintainer, 2026-11-23; decision record: issue
  #70): NUM-019 stays `verified` with limit (1) stated: its
  acceptance vector NUM019-NBODY-LT-CONTRIBUTION is asserted only in the
  nightly tier, not in per-PR CI. OI-81 qualifies this requirement: add a
  per-PR assertion for that vector.
```

### NUM-020 — Second independent check of the EIH transcription

```yaml
id: NUM-020
title: "Independent second check of DE430 Eq. 27 / DE440 §3.1 against the typeset PDFs"
status: draft
criticality: high
verification: inspection
statement: >-
  Before release, the EIH equation (DE430 Eq. 27 / DE440 §3.1) SHALL be
  transcribed and checked a second time, independently, against the typeset
  PDFs. Every UNVERIFIED item in Journal #4 SHALL be tracked as an issue.
acceptance: >-
  A signed review record of the second transcription exists, and each Journal
  #4 UNVERIFIED item in OPEN-ITEMS.md has a linked issue.
source: >-
  docs/strategy/journal/04-numerical-methods.md §4 R5 and NUM-020; Folkner et
  al. 2014, IPN PR 42-196; Park et al. 2021 §3.1.
parent: null
related: [PHY-014, PHY-018, NUM-017]
notes: >-
  SIGN-OFF 2026-10-21 (EIH equation; maintainer, Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280).
  The maintainer answered "Signed off" ("I reviewed it; Eq. 27 transcription
  in journal R5 and eih.rs matches DE430/DE440. Unblock WP22/23 (with D1: all
  bodies).") after reviewing the agent-prepared checklist, rows 0–17
  (typeset term, Journal #4 R5 line, code line). Pinned code: m4-eih
  78d5a4c7fd7141515d3d9aa6bdfa7218624bad81; crates/ferroastro-eih/src/eih.rs
  blob 9f8a3fb82763f8f3438c3164d8ada28c1be4c247, barycentre.rs blob
  9b43722da143629853327f8b12ae292e709414ff, lib.rs blob
  adc3085c59615ef399106aa0296ffff81ba64531,
  crates/ferroastro-forces/src/nbody/terms.rs blob
  5c4dea6370911c298eb76f28807bdc97d7e2fbca; journal
  docs/strategy/journal/04-numerical-methods.md blob 37a85701…, lines
  269–285. Sources, read from 200 dpi page images, not the text layer:
  DE430 (Folkner et al. 2014, IPN PR 42-196, sha256
  76df76941ccc2602df03daa5bd1a3a0d5a54ba20e313c78f42f572fac3ed196f) p. 12
  (§III.A, Eq. 27 and the paragraph after it), p. 4 (Eqs. 1–2), p. 5
  (Eqs. 3–4); DE440 (Park et al. 2021, sha256
  96c3945deb12e0f0843c2bf0703d3542d950cf85ff903b1fe11a501634f68ee0) p. 5
  (§3.1, Eq. 27), p. 2 (Eqs. 1–2). No sign, coefficient or index difference
  was found between the two PDFs, Journal #4 R5 and eih.rs. If eih.rs,
  barycentre.rs or terms.rs changes blob after this pin, the affected rows
  must be re-checked against the diff. OI-33 is closed by this sign-off.
  The second clause of the statement (a linked issue per Journal #4
  UNVERIFIED item) is not covered by this sign-off.
  Decisions recorded with the sign-off. D1 (body scope): DE430 p. 12 states
  "The summation is over all bodies: Sun, Moon, planets and asteroids", and
  DE440 p. 5 "the summations are over all bodies". The maintainer chose
  "Match DE440: all bodies": the 1PN EIH acceleration is evaluated for every
  body (Sun, planets, the Moon, asteroids and KBOs), each with its own 1PN
  terms, with the sums over all bodies. This supersedes the Majors-only
  interpretation at the pin (eih.rs Tier::Major); see PHY-014 and NUM-009.
  The maintainer's ruling on #13 (2026-10-21,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/13#issuecomment-6306750993)
  repeats it: the Moon and the asteroids are required, and #17 does not
  merge with a Majors-only EIH. D2 (provenance of the Newtonian
  r̈ⱼ substitution): DE430 p. 12 states both the summation scope and that
  using the Newtonian acceleration in the two aⱼ terms is accurate to
  O(c⁻²); DE440 Eq. 27 and its text say neither. The citation for NUM-018's
  default is therefore DE430 p. 12 (crates/ferroastro-eih/TRANSCRIPTION.md
  T12/T13 should be corrected on the build branch). D3 (geocentric Moon):
  Eih accumulates the Earth and Moon corrections barycentrically, and the
  Moon − Earth variable receives their difference, while NewtonianMutual
  skips the Earth–Moon pair, which GeocentricMoon supplies. This was judged
  consistent (the 1PN correction of the relative acceleration is the
  difference of the two barycentric corrections); it is noted for code
  review of the WP22/WP23 wiring, not as a transcription issue.
  RE-CHECK SIGNED OFF 2026-11-12 (maintainer, questionnaire answer "Signed
  off"): WP22 changed the pinned files. The re-check checklist (18 rows:
  12 unchanged, 2 changed-equivalent, 4 changed rows 12, 13, 16, 17 read
  against DE430 p. 12, DE440 p. 5 and DE430 Eqs. 2-3) was signed against
  m4-eih bdcec8b: eih.rs deefc428, barycentre.rs dcaa4bbf, terms.rs
  76e3a354. After the sign-off, c86d328 forced v = a = 0 for bodies that do
  not move (the signed Ring rule) and added minor-reaction accessors; no
  Eq. 27 term changed (judge reading 2026-11-12). Current blobs: eih.rs
  362a7603, terms.rs 7047ae8f. Any further change to these files needs a
  re-check of the affected rows.
```

### NUM-021 — SIMD force kernels with bitwise reproducibility

```yaml
id: NUM-021
title: "SoA SIMD force kernels, exact 1/r³, fixed reduction order, bitwise reproducible"
status: draft
criticality: medium
verification: test
statement: >-
  Force kernels SHALL use a structure-of-arrays layout with SIMD (f64x4/x8),
  an exact 1/r³ (≤ 1 ulp), a fixed reduction order and an explicit FMA policy,
  and SHALL be bitwise reproducible across thread counts.
acceptance: >-
  A CI test shows bitwise-identical results across thread counts. Target:
  speedup ≥ 2.5× versus scalar at N = 16.
source: >-
  docs/strategy/journal/04-numerical-methods.md §5 and NUM-021.
parent: null
related: [TST-005, STD-003, NUM-023]
notes: >-
  The 2.5× speedup target has UNVERIFIED feasibility. Stable SIMD crate APIs
  (wide, pulp) are UNVERIFIED; std::simd is nightly. Any unsafe SIMD code needs
  an ADR (STD-003).
```

### NUM-022 — Run-level parallelism

```yaml
id: NUM-022
title: "Run-level parallelism (rayon) and optional SIMD batch-lane integration"
status: draft
criticality: low
verification: test
statement: >-
  FerroAstro SHALL provide run-level parallelism (rayon) for ensembles and β/γ
  sweeps, plus optional SIMD batch-lane integration of independent initial
  conditions.
acceptance: >-
  Throughput scales linearly with the number of performance cores of a
  homogeneous, otherwise idle runner (SMT off) when the number of runs is at
  least the number of cores; heterogeneous or shared machines report the
  efficiency (maintainer decision 2026-11-12, #18 review; previously: no hardware qualifier; WP26-3 failed beyond 4
  threads on a shared machine).
source: >-
  docs/strategy/journal/04-numerical-methods.md §5 and NUM-022.
parent: null
related: [NUM-021]
notes: >-
  The within-step threading crossover and heyoka's batch mode are UNVERIFIED.
  BUILD STATUS (sync 2026-10-20; WP13 on m3-newtonian-nbody): run_batch in
  ferroastro-propagate (rayon behind the parallel feature) is implemented, and
  crates/ferroastro-propagate/tests/scenario_runs.rs::same_scenario_twice_and_batch_thread_counts_are_bitwise asserts that a
  batch of 8 runs gives bitwise-identical results with 1 and 8 threads and
  equals the single runs. The linear-scaling acceptance is NOT asserted and
  NOT met yet: the build machine is shared with other users' jobs, so a
  scaling measurement there is not evidence, and CI-008 confines speed
  claims to the one recorded machine under controlled load. The single
  measurement (4.57 s on 1 thread vs 1.04 s on 8, speed-up 4.38 against an
  ideal of 4.5 for that mix of run lengths) is reported only (WP13 deviation
  9). The acceptance is unchanged; SIMD batch lanes are not built.
```

### NUM-023 — Round-off diagnostics

```yaml
id: NUM-023
title: "Round-off diagnostics: Brouwer-law slope fits and forward–backward reversibility"
status: draft
criticality: medium
verification: test
statement: >-
  FerroAstro SHALL provide round-off diagnostics: energy, angular-momentum and
  SSB drift versus t with a Brouwer-law slope fit (expected ½ and 3/2), and the
  forward–backward reversibility error.
acceptance: >-
  In NUM-001 f64 runs the fitted slopes are within ±0.1 of the Brouwer values.
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.4 and NUM-023; Brouwer 1937,
  AJ 46, 149.
parent: null
related: [NUM-001, NUM-003]
notes: >-
  MAINTAINER RULING 2026-10-21 (on #13,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/13#issuecomment-6306750993):
  NUM-023 BLOCKS M3 and #13. #13 does not merge until NUM-023 passes with an
  asserting test at the long-ensemble length (≥ 5e7 steps), where the build
  branch measured an energy slope of 0.629 against ½ ± 0.1. A known-failure
  guard (nightly_num023_long_ensemble_known_failure) no longer satisfies
  this requirement. If the fix is the pc_b_from_g predictor, it must become
  the asserted default path, not a report-only knob. The ±0.1 tolerance is
  not widened. Evidence history: docs/strategy/IMPLEMENTATION-NOTES.md
  (WP3 NUM-023 section; the NUM-023 investigation).
  STATE AFTER THE RULING: pc_b_from_g became the Ias15Config default on
  2026-11-08 and #13 merged on 2026-11-12. The asserting tests are
  nightly_num023_brouwer_slopes_ias15_f64 and
  nightly_num023_long_ensemble_brouwer_slopes_ias15_f64
  (crates/ferroastro-ladder/tests/num023_brouwer.rs, vectors
  NUM023-ENERGY-SLOPE and NUM023-PHASE-SLOPE, ±0.1); both are nightly tier
  (#[ignore]) and the nightly tier has not run in CI.
  LOCAL RUN, NOT CI EVIDENCE (recorded 2026-11-23): nightly tier (nextest
  profile nightly, release build) of main at e86984d
  (e86984d00a8e7a55961a6c11e1fc025cc414c34c), rustc 1.99.0 (b940084d7
  2026-09-28), cargo-nextest 0.9.148, Linux x86_64, 32 CPUs,
  FA_REQUIRE_DATA=1, started 2026-11-22T16:20:08Z on the maintainer's
  machine; the log is not committed (kept as
  fa-evidence/2026-11-22-e86984d-rustc-1.99.0/nightly-tier.log; read
  2026-11-23 while that tier's last test was still running, sha256 then
  e126e246…6be1e16a). Numbers as printed in that log, IAS15 epsilon = 1e-9,
  safety = 0.25, pc_tolerance = 1e-16, formal 1-sigma:
  (1) nightly_num023_brouwer_slopes_ias15_f64, PASS (26.5 s): 64 runs ×
  2000 orbits, 9783718 IAS15 steps in total; energy slope 0.436 ± 0.011
  (|Δ| from ½ = 0.064), phase slope 1.411 ± 0.014 (|Δ| from 3/2 = 0.089),
  angular-momentum slope 0.477 ± 0.017 (reported, not asserted).
  (2) nightly_num023_long_ensemble_brouwer_slopes_ias15_f64, PASS (83.7 s):
  32 runs × 20 000 orbits, 48915142 IAS15 steps in total; energy slope
  0.466 ± 0.011 (|Δ| = 0.034), phase slope 1.442 ± 0.009 (|Δ| = 0.058),
  angular-momentum slope 0.485 ± 0.009 (reported).
  (3) nightly_num023_forward_backward_reversibility, PASS (11.3 s): 1000
  orbits forward (76430 steps) and back, |dr| = 8.581e-5 km, |dr|/|r0| =
  1.230e-12 (reported; NUM-023 gives no acceptance value for it).
  LIMITS OF THAT RUN: the long ensemble took 4.89e7 steps, just under the
  "≥ 5e7 steps" of the ruling (the step count is not asserted); the phase
  slope of the default ensemble uses 0.089 of the 0.1 tolerance. In the same
  log the N-body ensemble nightly_nbody_brouwer_energy_slope_with_solar_j2
  (32 runs × 100 000 yr, 1.011e9 steps) measured an energy slope of
  0.065 ± 0.025 against NUM023-ENERGY-SLOPE, which that test prints as a
  KNOWN FAILURE (the f64-evaluated energy error stays on its evaluation
  floor; the test passes on its documented-failure bound), so
  NUM-023 is shown for the two-body ensembles only, not for the N-body
  model. Status unchanged (draft).
```

### NUM-024 — Benchmark suite against Subbotin 2023

```yaml
id: NUM-024
title: "Benchmark: 40-yr EIH 16-major + 343-minor run in f64 and mixed DD"
status: draft
criticality: medium
verification: demonstration
statement: >-
  FerroAstro SHALL maintain a benchmark suite with a 40-yr EIH run of 16 Major
  + 343 Minor bodies in f64 and in mixed DD, and SHALL publish wall times
  against Subbotin's 81 s (f64) and 246 s (mixed DD), hardware-normalised.
acceptance: >-
  Criterion benchmarks run in CI (CI-008 conditions). The 40-yr NUM-024 runs
  (16 Major + 338 Minor, DE440 set) are timed and reported against Subbotin
  et al. 2023 Table 1 (81 s / 246 s) as context only. The comparison is not
  assessed while hardware (OI-44) and workload (~338 vs ~642 small bodies)
  differ (maintainer decision 2026-11-12, #18 review; previously: "within 1× of 81 s / 246 s on comparable hardware").
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.4, §5 and NUM-024; Subbotin
  et al. 2023 Table 1.
parent: null
related: [CI-008, NUM-007, NUM-009, DEP-014]
notes: >-
  Subbotin's CPU is unspecified in what was read, so hardware normalisation is
  UNVERIFIED. Reference speed ≈ 0.35 ms/step (233,760 steps).
```

### NUM-025 — Taylor-series integrator (stretch)

```yaml
id: NUM-025
title: "Stretch: Taylor-series integrator with AD expression graph and variational equations"
status: draft
criticality: low
verification: test
statement: >-
  (Stretch goal.) FerroAstro SHALL provide a Taylor-series integrator with an
  automatic-differentiation expression graph (heyoka/TaylorIntegration.jl
  class) supporting variational equations.
acceptance: >-
  Agrees with NUM-001 to round-off, and passes an Apophis 2029 encounter test.
source: >-
  docs/strategy/journal/04-numerical-methods.md §1.2 and NUM-025; Biscani &
  Izzo 2021, MNRAS 504, 2614; Pérez-Hernández & Benet 2022.
parent: null
related: [NUM-001, NUM-028]
notes: >-
  The jet cost factor is UNVERIFIED. The Apophis acceptance has no numeric
  tolerance in the journal yet.
  ADR-0020 (2026-12-13, proposed): the variational/STM capability is now
  stated integrator-agnostically by NUM-028 and first delivered through
  ferro-fidelity's Runge–Kutta pairs (NUM-026); this requirement's statement, acceptance and
  status are unchanged, and its variational clause will be checked against
  NUM-028's vectors when it is built.
```

### NUM-026 — Use of the ferro-fidelity ODE layer for second-order models

```yaml
id: NUM-026
title: "SecondOrderSystem models integrate through ferro-fidelity-ode via an adapter; ABM's DP8 start-up uses ferro-fidelity's DOP853 table bit-identically"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL integrate any SecondOrderSystem through the
  ferro-fidelity ODE layer (ferro-fidelity NUM-030 to NUM-033), taken at
  the full-SHA pin of ADR-0017, by an adapter in ferroastro-integrators
  that fixes the state layout, units and time argument. The DP8 start-up of
  NUM-002 SHALL use ferro-fidelity's DOP853 table instead of the private
  copy in ferroastro-abm, with every ABM output and checkpoint
  bit-identical to the commit before the move.
acceptance: >-
  (a) On Kepler orbits at pre-registered eccentricities and spans, the
  adapter's DOPRI5 and DOP853 runs agree with ferroastro-analytic's
  propagator within a pre-registered factor of the requested tolerance, in
  f64 and double-double. (b) On pre-registered orbit problems the end states
  agree with Hipparchus 4.0.3 DormandPrince54Integrator and
  DormandPrince853Integrator (existing Orekit oracle image, documented API)
  within a pre-registered band; step counts are reported, not asserted.
  (c) After the table move, every vector citing NUM-002 passes unchanged and
  the move PR reproduces the vector ABM-DP8-MOVE-DIGEST (a SHA-256 digest
  of ABM outputs and checkpoints, orders 8–14, f64 and double-double, PECE
  and PECEC, on pre-registered scenarios), registered on main before the
  move PR; and a test compares the two DOP853 tables pair by pair
  (ABM-DP8-TABLE-MISMATCHES, value 0). Whether the two tables, of
  different provenance, are identical is a condition this checks, not an
  assumption. Both vectors have f64 rows (required) and double-double rows;
  ferro-fidelity refines the double-double low words beyond the 30-digit
  decimals (ADR-0012 there), so a double-double difference is handled as a
  golden-change with maintainer approval (ADR-0020 item 2). Factors and bands are TO BE MEASURED and pre-registered
  (ADR-0004); none is stated here.
source: >-
  ADR-0020 (owner decision D-A of 2026-12-13: generic solvers in
  ferro-fidelity); ferro-fidelity ADR-0012 and NUM-030 (ferro-fidelity PR
  #53); docs/strategy/COVERAGE-MAP.md gap 2.
parent: null
related: [NUM-002, NUM-006, NUM-027, NUM-028, NUM-029]
notes: >-
  New 2026-12-13; re-scoped the same day after the founder placed the
  generic solvers in ferro-fidelity (D-A). On M5's key list by decision
  D-B (2026-12-13). Criticality high by founder decision D-D (2026-12-13).
  The methods,
  error control (including the per-method step-size exponents) and the
  generic evidence are ferro-fidelity's (NUM-030); this requirement holds
  only FerroAstro's adapter, orbit evidence and the table move. Depends on
  ferro-fidelity ROADMAP step 10.
```

### NUM-027 — Orbit events through the ODE layer

```yaml
id: NUM-027
title: "Perihelion and other orbit events located through ferro-fidelity-ode's switching-function API under NUM-010's conventions"
status: draft
criticality: high
verification: test
statement: >-
  Orbit events of runs on the ferro-fidelity ODE layer (r·v = 0 perihelion
  first) SHALL be located through ferro-fidelity's switching-function API
  (ferro-fidelity NUM-031) and SHALL meet NUM-010 as written for every
  integrator.
acceptance: >-
  (a) NUM-010's acceptance, by reference (its location bound and its
  reporting of the drift from analytic times), on a Kepler orbit run with
  DOPRI5 and DOP853 through the adapter. (b) Event times on a pre-registered
  orbit problem agree with Hipparchus 4.0.3 event detection within a
  pre-registered band (TO BE MEASURED). The invariance of the nominal steps
  under events is asserted under NUM-029, not here.
source: >-
  ADR-0020; NUM-010; ferro-fidelity ADR-0012 and NUM-031 (PR #53).
parent: null
related: [NUM-010, NUM-026, NUM-029]
notes: >-
  New 2026-12-13; re-scoped after D-A. On M5's key list (D-B). Two roots
  inside one step are not detected by ferro-fidelity's events; for
  perihelion the orbit's step count per revolution makes that impossible in
  practice, and the run's h_max is set accordingly (to be shown by a
  pre-registered behaviour check).
```

### NUM-028 — Force-model Jacobians and the state-transition matrix for orbits

```yaml
id: NUM-028
title: "Jacobians of force models (point mass and J2 first) with a dual-number and finite-difference checker; STM and parameter sensitivities of N-body states"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide a Jacobian extension of SecondOrderSystem
  (da/dx, da/dv, da/dp) and implement it first for the Newtonian point-mass
  N-body term and the solar J2 term (hand-written closed forms), with GM
  and J2 as parameters, and SHALL obtain the Jacobians of the 1PN EIH,
  Lense–Thirring and tidal terms by forward-mode dual-number evaluation of
  their Real-generic force code in production (ADR-0020 D-C); a system
  without a Jacobian SHALL be refused with a typed FA-E error when an STM
  is requested. The dual-number type's value part SHALL be bit-identical to
  the backend's arithmetic. A Jacobian checker SHALL compare every
  hand-written Jacobian with the dual-number evaluation and with central
  differences, and every dual-number Jacobian with central differences. Through the
  ferro-fidelity augmentation (ferro-fidelity NUM-032) it SHALL return the
  6N x 6N state-transition matrix and the parameter sensitivities of
  N-body states as typed quantities, for the accepted step sequence
  treated as fixed. When an STM is requested at a located event that
  defines a surface, it SHALL apply the event-time correction
  dy(t_e)/dy0 = Phi + f(t_e, y(t_e)) dt_e/dy0, with
  dt_e/dy0 = −(dg/dy · Phi)/(dg/dt), f the first-order state derivative
  (v, a) at t_e, and dg/dt the total derivative g_t + g_y · f. It SHALL do
  so for terminal events (on the returned matrix) and non-terminal events
  (on the reported event matrix only, the integration continuing with the
  uncorrected Phi), and SHALL refuse a grazing crossing (dg/dt below its
  registered floor) with a typed error.
acceptance: >-
  (a) Kepler: the STM agrees with Goodyear's (1965) closed-form two-body
  partials and with the dual-number derivative of ferroastro-analytic's
  propagator, at pre-registered eccentricities and spans. (b) Newtonian
  dynamics only, on pre-registered N-body problems in which every body has
  non-zero GM: |Phi^T J_m Phi − J_m| with the mass-weighted form of the
  (x, v) layout, J_m = [[0, M], [−M, 0]], M = diag(m_i I_3), m_i
  proportional to GM_i (the standard J holds only for equal masses), and
  |det Phi − 1| (a does not depend on v); the composition error
  ||Phi(t2,t0) − Phi(t2,t1) Phi(t1,t0)|| on every problem. At 1PN the
  weighted-form and determinant checks do not apply (velocity-dependent
  forces); 1PN STMs are checked by composition, (c) and central
  differences of whole integrations with the step sequence frozen. (c) Checker: the point-mass and J2 Jacobians
  agree with the dual-number evaluation and with central differences, and
  the dual-number 1PN EIH, Lense–Thirring and tidal Jacobians agree with
  central differences; evaluating each force term on the dual type leaves
  its value bit-identical to the plain backend. (d)
  Oracle: the STM of a Kepler and a pre-registered small N-body problem
  agrees with Orekit 13.1.9 / Hipparchus 4.0.3 (documented matrices API).
  (e) Event correction: the corrected STM at a perihelion event agrees
  with central differences of the located event state. Each within its
  pre-registered band, f64 and double-double; all bands TO BE MEASURED
  (ADR-0004). The STM's own accuracy under the default error norm is
  measured and reported.
source: >-
  ADR-0020; ferro-fidelity ADR-0012 and NUM-032 (PR #53); Goodyear 1965,
  AJ 70, 189–192, and Shepperd 1985, Celest. Mech. 35, 129–144 (both
  unverified recalls, to be confirmed); Hairer, Nørsett & Wanner 1993,
  Solving ODEs I, §I.14 (section to be confirmed); Rein & Tamayo 2016, MNRAS 459, 2275 (paper only,
  DEP-008); docs/strategy/COVERAGE-MAP.md §5 and §7.
parent: null
related: [NUM-025, NUM-026, NUM-029, NUM-006]
notes: >-
  New 2026-12-13; re-scoped after D-A. On M5's key list (D-B). RELATION TO
  NUM-025: NUM-025 (stretch, low; Taylor integrator with an AD expression
  graph supporting variational equations) is unchanged; NUM-028 states the
  STM capability for orbits independently of the integrator, first
  delivered through ferro-fidelity's RK pairs; NUM-025's variational
  clause will be checked against NUM-028's vectors. The dual-number type is
  production code since founder decision D-C (2026-12-13); by D-F it lives
  in ferro-fidelity at L0 (crate ferro-fidelity-dual, ferro-fidelity
  ADR-0013, ROADMAP step 11). It is
  first-order AD, not NUM-025's Taylor jets. Criticality high by D-D. The
  cost of dual evaluation is TO BE MEASURED. Former open question Q4 is
  answered by D-C. The Goodyear page range is to be confirmed.
```

### NUM-029 — Determinism of FerroAstro's use of the ODE layer

```yaml
id: NUM-029
title: "STM requests leave the nominal trajectory bit-identical; checkpoints carry the ODE layer's state; reproducible for the FerroAstro commit and the pinned ferro-fidelity commit"
status: draft
criticality: high
verification: test
statement: >-
  For a FerroAstro commit with its pinned ferro-fidelity commit, a
  platform and a backend, runs through the ferro-fidelity ODE layer SHALL
  be bitwise deterministic; requesting the STM, dense output, output times
  or non-terminal orbit events through FerroAstro's path SHALL leave the
  nominal trajectory bit-identical (under ferro-fidelity's default error
  norm); and FerroAstro checkpoints (CI-010) SHALL carry the ODE layer's
  checkpoint so that a resumed run continues bit for bit.
acceptance: >-
  Tests assert, for DOPRI5 and DOP853 through the adapter in f64 and
  double-double: (a) two runs of the same scenario bit-identical; (b) the
  nominal step endpoints bit-identical, through FerroAstro's adapter with
  a SecondOrderSystem and the typed-state mapping (the generic layer's own
  invariance is ferro-fidelity NUM-033's), with and without each of the STM,
  dense output, output times and a non-terminal event; (c) a run
  checkpointed and resumed in a fresh process bit-identical to the
  uninterrupted run (as CI-010). The f64 controller and the FMA sites are
  ferro-fidelity's and tested there (ferro-fidelity NUM-033).
source: >-
  ADR-0020; TST-005; NUM-021; CI-010; ADR-0013; ADR-0017 item 4;
  ferro-fidelity NUM-033 (PR #53).
parent: null
related: [TST-005, NUM-021, CI-010, NUM-026, NUM-027, NUM-028]
notes: >-
  New 2026-12-13; re-scoped after D-A. On M5's key list (D-B). Every
  clause is now asserted by a test; nothing is left to inspection.
```
