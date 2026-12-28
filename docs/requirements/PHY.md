<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# PHY — Physics truth data for the Mercury perihelion ladder

**Scope.** These requirements fix the expected value, tolerance, and primary source of every rung of the Mercury perihelion precession ladder (ORG-002). They also fix the canonical constants, the metadata every reported rate must carry, and the rule that no secondary or unverified value becomes a test oracle. Source: Journal #1 (`docs/strategy/journal/01-physics-truth-data.md`). The headline number is Park et al. (2017)'s **575.3100 ± 0.0015 ″/cy** in Mercury's mean-orbit frame. The ≈5600 ″/cy equinox-referred figure appears only as a constructed historical comparison (PHY-017). All tolerances are in arcseconds per Julian century (″/cy) unless stated otherwise.

Evidence labels carried over from the journal: **[P]** read in the primary source, **[C]** computed from [P] constants, **[S]** secondary transcription, **UNVERIFIED** not yet confirmed. See [OPEN-ITEMS.md](OPEN-ITEMS.md) for everything that still has to be checked.

Rungs in the Journal #1 table that have no dedicated requirement yet: N-SELF (0.0050, meaning UNVERIFIED), N-X cross terms (Σ = +0.0127), N-MOON (no primary value), J2-DE440 (0.02792, covered inside PHY-010) and GR-1PN-2B (finite-mass-ratio shift ≈ 7×10⁻⁶ ″/cy, covered by the μ note in PHY-001/PHY-004). N-AST (0.0012) has its own differential rung, PHY-019 (added 2026-10-14 after the red-team review, Journal #9). N-SELF, N-AST and N-X enter PHY-013 as part of the N-SUM total. PHY-020 (conformal gravity, added 2026-11-14) and PHY-021 (the Proper Time (Gill) kernel, added 2026-11-15) are not rungs: they are default-off comparison models outside the ladder (ADR-0016). PHY-022 (three-clock diagnostic, added 2026-11-15) is not a rung either: it is an opt-in clock diagnostic that changes no dynamics. PHY-024…PHY-027 (Earth orientation, added 2026-12-13 as drafts with ADR-0018) are not rungs either: they port the IAU 2006/2000A Earth-orientation family from ERFA and ingest EOP, serve no ladder rung, and form their own milestone, M7, after the ladder (owner decision of 2026-12-13). PHY-028…PHY-032 (added 2026-12-13 with ADR-0019, proposed) are not rungs: they are the default-off Earth and lunar physics (fields, Earth tides, lunar libration) and the residual report needed for the M5 DE440 reproduction.

---

### PHY-001 — Rung N-2B: Newtonian two-body shows zero precession

```yaml
id: PHY-001
title: "Rung N-2B: Newtonian Sun + Mercury shows zero perihelion precession"
status: draft
criticality: high
verification: test
statement: >-
  A Newtonian Sun + Mercury point-mass integration (rung N-2B) SHALL produce a
  fitted perihelion precession rate indistinguishable from zero. Any nonzero
  fitted rate SHALL be reported as integrator error, not as physics.
acceptance: >-
  Integrator: IAS15 (NUM-001) in f64 with compensated summation and its
  default adaptive step control; the integrator name and its settings are
  recorded in the output metadata. Over an integration span of at least
  1000 yr, the fitted |ϖ̇| < 1×10⁻⁶ ″/cy. The test output labels any residual
  rate as numerical error.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 (rung N-2B, analytic closed
  Kepler ellipse) and Requirements implied PHY-001.
parent: ORG-002
related: [NUM-001, NUM-015, NUM-023]
notes: >-
  Caveat C7: the gravitational parameter may be μ = GM☉ + GM_Mercury or GM☉
  alone, but the choice SHALL be documented. The two-body mass correction
  (≈7×10⁻⁶ ″/cy) does not affect this rung, which is exactly zero either way.
  Bound rationale (red-team review 2026-10-14, Journal #9): 1×10⁻⁶ ″/cy
  (≈1.2×10⁻¹⁴ rad/orbit) is far below the smallest asserted rung (N-AST
  0.0012 ± 0.0003, PHY-019; LT −0.0020, PHY-011), so integrator drift cannot
  masquerade as physics in any rung. The bound is integrator-specific: other
  integrators (e.g. DOP853 at rtol 10⁻¹²) can show secular truncation drift
  near 10⁻⁵ ″/cy and need their own stated bound. Integrators that propagate
  the Kepler problem analytically (Wisdom–Holman / WHFast Kepler drift,
  analytic Kepler propagators) are EXCLUDED from this test: they pass
  trivially, so a pass proves nothing.
```

### PHY-002 — DE440 canonical constants table

```yaml
id: PHY-002
title: "Precision rungs use DE440 constants from a single versioned, cited table"
status: draft
criticality: high
verification: test
statement: >-
  All precision rungs SHALL use the DE440 constants GMS, CLIGHT, AU, the
  planetary GMs, EMRAT, ASUN, J2SUN, MOISUN and OMGSUN exactly as published.
  The constants SHALL be loaded from a single versioned constants table in
  which every entry records its source citation.
acceptance: >-
  A unit test reads the constants (parsed at run time from the hash-pinned
  header.440 through the committed, value-free metadata table; #22) and asserts
  GM☉ = 132712440041.279419 km³ s⁻² (Park21 Table 2) and
  c = 299792.458 km/s. The test also asserts au = 149597870.700 km,
  ASUN = 696000 km, MOISUN = 0.06884, OMGSUN = 14.1844 °/day (Park21) and
  EMRAT = GMEarth/GMMoon of Park21 Table 2 to the printed precision. Every
  metadata entry has a non-empty citation (DE440hdr or Park21). The run-time
  values equal independent readers of the same JPL data bit for bit (live
  cross-check SYSTEM-HEADER-LIVE-CROSSCHECK-MAX-ULP: tools/oracles/header440.py
  and Orekit; REF-002). No header.440 value is committed to the repository.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §4 and PHY-002; Park et al.
  2021, AJ 161, 105, doi:10.3847/1538-3881/abd414; DE440 ASCII header.440
  (groups 1040/1041).
parent: ORG-002
related: [REF-002, PHY-003, TST-002, TST-003]
notes: >-
  Overlap with REF-002: REF-002 is authoritative for HOW the constants are
  obtained (parsed from header.440, never hand-transcribed). PHY-002 is
  authoritative for WHICH constants are used and the asserted values. The
  versioned table SHALL be built from header.440 (since #22: committed
  metadata, values read at run time from the hash-pinned file). UNVERIFIED: the units of
  GMSDOT (value read from header.440, not reproduced, #22; adopted inference 2026-10-20: a fractional rate in yr⁻¹,
  confirmed at M5 by a fit against de440.bsp, OI-04; it no longer blocks this
  requirement, because the table carries it with open_item and never asserts it);
  whether the DE440 paper quotes a GM☉ uncertainty or a J2 rationale (OI-06,
  qualifies only). Closed 2026-10-20: the exact au (OI-05: IAU 2012
  Resolution B2 read, au = 149 597 870 700 m exactly) and the header state
  frame and units (OI-23: SSB-centred ICRF, au and au/day; see REF-002 notes).
  Build evidence (WP2, m3-newtonian-nbody; revised by #22, maintainer decision
  2026-11-14): the committed crates/ferroastro-constants/data/de440-metadata.toml
  holds names, units, citations and the header pin only, no value; De440 reads
  the values at run time from the SHA-256-verified header.440
  (from_header_bytes, load_cached, embedded). The metadata-consistency test
  checks the pin against tests/data/MANIFEST.toml, and the live cross-check
  found 23/23 constants bit-identical with tools/oracles/header440.py and with
  Orekit 13.1.9 (orekit-data DE440 binary) on 2026-11-14. Planetary GMs (km³ s⁻²):
  Mercury 22031.868551, Venus 324858.592, Earth 398600.435507, Moon 4902.800118,
  Mars 42828.375816, Jupiter 126712764.1, Saturn 37940584.8418, Uranus 5794556.4,
  Neptune 6836527.10058, Pluto 975.5 (Park21 [P]).
```

### PHY-003 — IAU 2015 nominal values are quarantined

```yaml
id: PHY-003
title: "IAU 2015 B3 nominal values only in a separate nominal namespace"
status: draft
criticality: high
verification: test
statement: >-
  IAU 2015 Resolution B3 nominal values SHALL be available only under a
  separate `nominal` namespace, and ladder rungs SHALL NOT use them.
acceptance: >-
  A test asserts that no ladder-rung code path references the `nominal`
  namespace. Nominal values present: (GM)☉ᴺ = 1.3271244×10²⁰ m³ s⁻²,
  R☉ᴺ = 6.957×10⁸ m, (GM)ᴇᴺ = 3.986004×10¹⁴ m³ s⁻²,
  (GM)ᴊᴺ = 1.2668653×10¹⁷ m³ s⁻².
source: >-
  docs/strategy/journal/01-physics-truth-data.md §4 and PHY-003; Prša et al.
  2016, AJ 152, 41, doi:10.3847/0004-6256/152/2/41, Table 1.
parent: ORG-002
related: [PHY-002, TST-002]
notes: >-
  These are conversion constants, not best estimates. R☉ᴺ = 695700 km differs
  from the DE440 ASUN = 696000 km used for J2. Journal #5's illustrative vector
  file tagged the nominal GM☉ with requirement PHY-001; the correct tag is
  PHY-003.
```

### PHY-004 — Rung GR-SCHW, analytic

```yaml
id: PHY-004
title: "Rung GR-SCHW analytic: 6πGM/(c²a(1−e²)) gives 42.9805 ″/cy"
status: verified
criticality: high
verification: test
statement: >-
  The analytic Schwarzschild 1PN perihelion advance 6πGM/(c²a(1−e²)) per orbit,
  evaluated with the DE440 GM☉, c and au and the SW92 J2000 mean elements of
  Mercury, SHALL be computed and reported as rung GR-SCHW (analytic).
acceptance: >-
  With GM☉ = 132712440041.279419 km³ s⁻², c = 299792.458 km/s,
  au = 149597870.700 km, a = 0.38709927 au, e = 0.20563593 and 415.2009 orbits
  per Julian century (period from GM☉ + GM_Mercury), the result is
  5.01866×10⁻⁷ rad/orbit and 42.9805 ± 0.0001 ″/cy.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 [C] and PHY-004; cross-check
  Park et al. 2017, AJ 153, 121, doi:10.3847/1538-3881/aa5be2, Table 3
  (42.9799 ± 0.0009); Will 2014, Living Rev. Relativ. 17, 4, Eq. 65.
parent: ORG-002
related: [PHY-005, PHY-006, NUM-015, NUM-017, REF-010]
notes: >-
  HYPOTHESIS (UNVERIFIED): the 0.0006 ″/cy gap to Park17 comes from mean versus
  osculating a and e. Closing it needs a shifted by ≈ +312 km (8×10⁻⁶
  relative), the right order for Venus-driven short-period terms but not shown;
  other candidates are Park's fit/projection procedure and the element source.
  Journal #4 §4 quoted 42.981 ″/cy; that is a rounding error (42.98048 rounds to
  42.980), not an effect of its different elements (a = 0.38709893 au,
  e = 0.20563069), which change the result by only 2×10⁻⁶ ″/cy (corrected
  2026-10-14, red-team review, Journal #9). The ±0.0001 tolerance here is
  stated for the SW92 elements named above. The μ choice (GM☉ alone or
  GM☉ + GM_Mercury) SHALL be documented (caveat C7).
  μ CONVENTION, build evidence (sync 2026-10-20; WP11, WP13, WP14 on
  m3-newtonian-nbody): the analytic rate splits into a per-orbit advance and
  a mean motion n that converts it to ″/cy, and the two may use different μ.
  WP13 (review correction F5, commit 9fd3b40) adopted one convention for
  every analytic rate in ferroastro-analytic and ferroastro-ladder: the
  per-orbit advance uses the μ of the integrated dynamics (GM☉ for the test
  particle), and n = √((GM☉ + GM☿)/a³), as this acceptance states; the
  constant RATE_CONVENTION is printed in each rung's metadata. The shift
  against GM☉-only n is 3.567e-6 ″/cy. WP11 had proposed instead the rule
  "n uses the μ of the Keplerian problem that produced the elements" (test
  particle: GM☉; Sun–Mercury relative motion and Horizons elements:
  GM☉ + GM☿), and the WP14 NUM-013(a) scenario check
  (crates/ferroastro-diffrun/tests/num013a_scenario.rs, vector
  NUM013-ISOLATION-DIFF-SCENARIO) uses n from GM☉. The code therefore uses
  more than one convention. DECIDED 2026-10-21 (OI-77 closed): every ″/cy
  conversion uses n = √((GM☉ + GM☿)/a³), the two-body Keplerian μ, which
  matches the "Keplerian GM" Horizons prints. The WP14 harness is to be
  aligned. Every current tolerance exceeds the 3.6e-6 ″/cy difference.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence:
  crates/ferroastro-analytic/tests/phy004_gr_analytic.rs::gr_schw_analytic_rate_from_de440_and_sw92
  asserts vectors PHY004-GR-PER-ORBIT (5.01866e-7 rad, abs 5e-13),
  PHY004-ORBITS-PER-CY (415.2009, abs 5e-5) and PHY004-GR-RATE (42.9805 ±
  1e-4) from the run-time header.440 constants and the SW92 elements;
  ::gr_schw_analytic_rate_in_double_double repeats the rate in double-double.
  Both passed in `ci` run 45030787159 (push to main at e86984d, 2026-11-22;
  job `rust`, FA_REQUIRE_DATA=1). The Park17 gap hypothesis above stays
  UNVERIFIED; it is not part of the acceptance.
```

### PHY-005 — Rung GR-SCHW, numerical

```yaml
id: PHY-005
title: "Rung GR-SCHW numerical: 1PN test-particle integration reproduces 42.980 ″/cy"
status: verified
criticality: high
verification: test
statement: >-
  Integrating the 1PN Schwarzschild test-particle equations of motion with
  γ = β = 1 and fitting the secular perihelion rate SHALL reproduce the GR-SCHW
  value.
acceptance: >-
  The fitted rate is 42.980 ± 0.001 ″/cy and differs from the PHY-004 analytic
  value by at most 0.001 ″/cy.
source: >-
  docs/strategy/journal/01-physics-truth-data.md PHY-005; Park et al. 2017
  Table 3 (42.9799 ± 0.0009).
parent: ORG-002
related: [PHY-004, NUM-001, NUM-013, NUM-015, NUM-017]
notes: >-
  Equations of motion in PPN isotropic/harmonic gauge (NUM-017, Journal #4 R3).
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence:
  crates/ferroastro-ladder/tests/phy005_gr_schw.rs::gr_schw_numerical_reproduces_42_980
  asserts the PPN isotropic/harmonic gauge, vector PHY005-GR-NUM-RATE (42.98 ±
  1e-3) and vector PHY005-GR-NUM-MINUS-ANALYTIC (numerical minus the PHY-004
  analytic rate, 0 ± 1e-3), on a 1000-orbit run;
  ::gr_schw_in_double_double_matches_f64 repeats the rate in double-double.
  Both passed in `ci` run 45030787159 (push to main at e86984d, 2026-11-22;
  job `rust`, FA_REQUIRE_DATA=1). OI-70 (open) concerns N-body GR
  differentials under NUM-013, not this single-body acceptance.
```

### PHY-006 — Rung PPN: (2+2γ−β)/3 scaling

```yaml
id: PHY-006
title: "Rung PPN: GR-SCHW rate scales as (2+2γ−β)/3"
status: verified
criticality: high
verification: test
statement: >-
  With β and γ as free parameters, the GR-SCHW precession rate SHALL scale as
  (2+2γ−β)/3 relative to the γ = β = 1 value.
acceptance: >-
  For |γ−1| ≤ 10⁻³ and |β−1| ≤ 10⁻³, differential runs from identical
  initial conditions give rate(β, γ) / rate(1, 1) = (2+2γ−β)/3 to within 10⁻⁶
  relative. No absolute rate literal (e.g. 42.98) enters the assertion.
  Illustration only, not asserted: γ = 1, β = 1 + 3.9×10⁻⁵ shifts the rate by
  about −0.00056 ″/cy.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rung PPN-βγ and PHY-006;
  Will 2014, Living Rev. Relativ. 17, 4, Eq. 65.
parent: ORG-002
related: [REF-010, NUM-015, NUM-017]
notes: >-
  No external N-body code exposes PPN β/γ (Journal #3), so this rung is
  validated analytically only (REF-010). Sensitivity scale: β ±0.00056 ″/cy per
  Park17 σ_β; γ ±0.00066 ″/cy per Cassini σ_γ. Acceptance corrected 2026-10-14
  (red-team review, Journal #9): the earlier form "42.98 × (2+2γ−β)/3 to 10⁻⁶
  relative" could not pass, because 42.98 differs from the computed 42.98048 by
  1.1×10⁻⁵ relative.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence:
  crates/ferroastro-ladder/tests/phy006_ppn_scaling.rs::ppn_rate_scales_as_two_plus_two_gamma_minus_beta_over_three
  asserts vector PHY006-RATIO-REL-DEV (the ratio rate(β, γ)/rate(1, 1) against
  (2+2γ−β)/3, 1e-6) at five points on the edge of the 1e-3 range, each run
  asserting the initial-condition hash of the β = γ = 1 run; no absolute rate
  enters the ratio assertion. It passed in `ci` run 45030787159 (push to main
  at e86984d, 2026-11-22; job `rust`, FA_REQUIRE_DATA=1).
```

### PHY-007 — Rung SR-a: special-relativistic Kepler gives GR/6

```yaml
id: PHY-007
title: "Rung SR-a: SR kinetic energy in a Newtonian potential gives GR/6 = 7.1634 ″/cy"
status: verified
criticality: high
verification: test
statement: >-
  Rung SR-a SHALL use the Lagrangian L = −mc²√(1−v²/c²) + GMm/r (equivalently
  H = γmc² − μm/r) and SHALL name it in its output. Both the numerical rate and
  the analytic per-orbit value πGM/(c²p) SHALL be checked.
acceptance: >-
  Numerical ϖ̇ = GR-SCHW/6 = 7.1634 ± 0.001 ″/cy, and the analytic per-orbit
  advance πGM/(c²p) evaluated with PHY-004 inputs agrees with it.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rung SR-a, §5 and PHY-007;
  Lemmon & Mondragon, arXiv:1012.5438 v1 (1/6 factor).
parent: ORG-002
related: [NUM-015, NUM-016, PHY-009]
notes: >-
  Model-dependent: LM10 v6 claims 1/3 once a relativistic potential energy is
  added; Trump & Schieve (arXiv:physics/9805032) obtain zero in Stueckelberg
  covariant mechanics. The attribution of 1/6 to Sommerfeld and to a Goldstein
  Ch. 7 problem is UNVERIFIED. NUM-015 adds the exact-formula check
  2π[(1−μ²/c²h²)^(−1/2) − 1] at 10⁻⁶ relative.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence:
  crates/ferroastro-ladder/tests/phy007_sr_a.rs::sr_a_gives_one_sixth_of_gr
  asserts vector PHY007-SRA-NUM-RATE (7.1634 ± 1e-3), vector
  PHY007-SRA-ANALYTIC-RATE (πGM/(c²p) with the PHY-004 inputs, 7.1634 ± 1e-3)
  and the Hamiltonian string in the rung output. It passed in `ci` run
  45030787159 (push to main at e86984d, 2026-11-22; job `rust`,
  FA_REQUIRE_DATA=1). OI-07 (the Sommerfeld and Goldstein attribution) stays
  open; it qualifies this requirement and is not an oracle.
```

### PHY-008 — Rung SR-b: gauge-labelled velocity-only 1PN terms

```yaml
id: PHY-008
title: "Rung SR-b: velocity-dependent 1PN terms only, labelled by gauge"
status: verified
criticality: high
verification: test
statement: >-
  Rung SR-b output SHALL be labelled with its gauge. The documentation SHALL
  state that the split into velocity-dependent terms is not an observable and
  that SR-b is pedagogical, never "the SR part of GR".
acceptance: >-
  Isotropic/harmonic gauge: 7/6 × GR = 50.144 ± 0.002 ″/cy. Schwarzschild areal
  gauge: 5/6 × GR = 35.817 ± 0.002 ″/cy. A test rejects SR-b output that lacks
  a gauge label. The docs contain the not-an-observable statement.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rung SR-b, §5 [C] and
  PHY-008.
parent: ORG-002
related: [PHY-009, PHY-015]
notes: >-
  Journal values: 50.1439 (harmonic) and 35.8171 (areal). Only the full 1PN sum
  (2+2γ−β)/3 × GR-SCHW is coordinate-independent ("42.98" is shorthand for the
  GR-SCHW rate, never a test value; PHY-004 holds the asserted value). The
  areal-gauge run is a labelled exemption from NUM-017's
  no-Schwarzschild-coordinate rule.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence, in crates/ferroastro-ladder/tests/phy008_sr_b.rs:
  ::sr_b_harmonic_and_areal_give_seven_and_five_sixths asserts vectors
  PHY008-SRB-HARMONIC-RATE (50.144 ± 2e-3) and PHY008-SRB-AREAL-RATE (35.817 ±
  2e-3) and that each report carries its gauge label;
  ::sr_b_output_without_gauge_is_rejected_and_docs_say_not_observable asserts
  that a report built without a gauge is refused (FA-E0602) and that the crate
  documentation contains the not-an-observable statement. Both passed in `ci`
  run 45030787159 (push to main at e86984d, 2026-11-22; job `rust`,
  FA_REQUIRE_DATA=1).
```

### PHY-009 — Term-by-term 1PN coefficient check

```yaml
id: PHY-009
title: "Per unit coefficient, 1PN Lagrangian terms A, B, C, D give 8, 4, 2, 2 units"
status: verified
criticality: high
verification: test
statement: >-
  For the test-particle Lagrangian L = ½v² + U + ε[A v⁴ + B U v² + C U² +
  D U (n·v)²], each coefficient switched on alone SHALL reproduce its
  per-orbit advance in units of πGM/(c²p).
acceptance: >-
  Per unit of coefficient, A, B, C and D individually give 8, 4, 2 and 2 ×
  πGM/(c²p) per orbit (so the SR kinetic value A = 1/8 gives 1) to within 10⁻³
  relative.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §5 [C] and PHY-009 (numerically
  confirmed in-session with sympy + DOP853 at e = 0.2, ε = 10⁻⁴: 1.000 at
  A = 1/8, then 3.999, 2.000, 2.000 for unit B, C, D).
parent: ORG-002
related: [PHY-007, PHY-008, NUM-017]
notes: >-
  Corrected 2026-10-14 (red-team review, Journal #9): the earlier text listed
  A → 1, which holds only at A = 1/8; a test that sets A = 1 must expect 8.
  The D term U(n·v)² is the areal-gauge form, so the D-term check is a labelled
  exemption from NUM-017's no-Schwarzschild-coordinate rule.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence:
  crates/ferroastro-ladder/tests/phy009_coefficients.rs::each_coefficient_alone_gives_its_units
  asserts vectors PHY009-UNITS-PER-A, -B, -C, -D (8, 4, 2, 2) and
  PHY009-UNITS-A-EIGHTH (1), each to 1e-3 relative. It passed in `ci` run
  45030787159 (push to main at e86984d, 2026-11-22; job `rust`,
  FA_REQUIRE_DATA=1).
```

### PHY-010 — Rung J2: solar quadrupole

```yaml
id: PHY-010
title: "Rung J2: solar oblateness gives 0.02860 ″/cy at J2 = 2.25×10⁻⁷"
status: verified
criticality: high
verification: test
statement: >-
  Rung J2 SHALL be checked against the analytic per-orbit advance
  3πJ₂R☉²/p² with R☉ = 696000 km, and the numerical rung SHALL match it. The
  solar pole orientation used SHALL be documented.
acceptance: >-
  Analytic: 0.02860 ″/cy at J2 = 2.25×10⁻⁷ and 0.02792 ″/cy at the DE440
  J2SUN (read from header.440 at run time; #22). Numerical rung matches the analytic value
  within ±0.0005 ″/cy. Pole orientation is recorded in the output metadata.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rungs J2 / J2-DE440 and
  PHY-010; Park et al. 2017 (0.0286 ± 0.0011).
parent: ORG-002
related: [NUM-013, NUM-015, NUM-019, PHY-015]
notes: >-
  The planar formula applies to an orbit in the solar equatorial plane; the
  solar equator is inclined ~3.4° to Mercury's mean orbit (Journal #4 §3.1).
  NUM-015 adds the inclined-orbit check (citation for the inclined formula
  UNVERIFIED). NUM-013 asserts the differential-run value within 10⁻⁴; see the
  NUM-013 notes for how the two tolerances relate.
  SOLAR POLE, build evidence (sync 2026-10-20; WP9 and WP12 on
  m3-newtonian-nbody): the default solar pole is the IAU WGCCRE 2015 pole,
  RA 286.13°, Dec 63.87° (Pole::sun_wgccre2015 in ferroastro-frames), read
  from NAIF pck00011.tpc (BODY10_POLE_RA/DEC, sha256 3dff7b1d…e28bb1, citing
  Archinal et al. 2018, which itself was not opened) into vectors
  SUN-POLE-IAU-RA/DEC; data test data_naif_pck_solar_pole checks them, and
  data_frame_rotations_reproduce_horizons… reproduces Horizons' IAU_SUN frame
  to 4.7e-16. The pole is configurable and travels with the rotation as
  metadata (crates/ferroastro-frames/tests/num014_frame_definitions.rs::solar_equator_pole_is_configurable_and_recorded). In that real geometry
  (i = 3.381087°) the numerical J2 rung at Park's J2 gives 0.0284524 ″/cy
  against Park17 Table 3 0.0286 ± 0.0011 (WP4). Not verified: that DE440's
  own J2 term uses this pole, and whether DE440 applies solar J2 to the
  asteroids; FerroAstro's N-body SolarJ2WithReaction acts on Major bodies
  only (WP12 deviations 3 and 4; OI-76).
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence, in crates/ferroastro-ladder/tests/phy010_j2.rs:
  ::j2_analytic_values_with_phy004_inputs asserts vectors
  PHY010-J2-PARK-ANALYTIC-RATE (0.0286, abs 5e-6) and
  PHY010-J2-DE440-ANALYTIC-RATE (0.02792, abs 5e-6, J2SUN read from header.440
  at run time); ::j2_numerical_matches_planar_oracle_in_equatorial_geometry
  asserts vector PHY010-J2-NUM-MINUS-ANALYTIC (± 5e-4) for rungs J2 and
  J2-DE440 and that the output metadata record the pole. Both passed in `ci`
  run 45030787159 (push to main at e86984d, 2026-11-22; job `rust`,
  FA_REQUIRE_DATA=1). Open items that qualify this requirement and block none
  of its acceptance: OI-11, OI-37 (the inclined check belongs to NUM-015,
  which stays unverified), OI-50 and OI-76.
```

### PHY-011 — Rung LT: solar Lense–Thirring

```yaml
id: PHY-011
title: "Rung LT: solar Lense–Thirring gives −0.0020 ″/cy"
status: verified
criticality: high
verification: test
statement: >-
  Rung LT SHALL use S☉ = 1.90×10⁴¹ kg m² s⁻¹ (DE440 MOISUN × M☉R☉² × OMGSUN)
  and the INPOP21a Eq. 1 acceleration (equivalently DE440 §3.4 Eqs. 37–39).
acceptance: >-
  The rung yields −0.0020 ± 0.0002 ″/cy. The analytic check
  ϖ̇ = −4GS/(c²a³(1−e²)^(3/2)) at I ≈ 0 gives −0.00202 ″/cy.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rung LT and PHY-011; Park
  et al. 2017; Park et al. 2021; INPOP21a (Fienga et al. 2021, Notes Sci. Tech.
  IMCCE S110) Eq. 1; Park et al. 2021 §3.4 Eqs. 37–39.
parent: ORG-002
related: [REF-010, NUM-013, NUM-015, NUM-019]
notes: >-
  LT is ~7% of the oblateness precession (Park21); INPOP21a says ~10% of the
  oblateness acceleration.
  OI-35 CLOSED 2026-10-21 (maintainer sign-off, Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280:
  "Confirm; Sun reaction on; LT all bodies"). Read from the typeset pages:
  DE440 §3.4 Eqs. 37–39 (Park et al. 2021 p. 7, sha256 96c3945d…e8f0ee0)
  and INPOP21a Eq. 1 (Fienga et al. 2021, IMCCE note S110, p. 5, sha256
  5fc3b7295a9664dadb25867cdc5893ce91cff0205bd03c972a2a8d67fffb89a5). Both
  equal Journal #4 R3b: a_LT = (1+γ)GS/(c²r³)[3(r·ŝ)(r×v)/r² + v×ŝ], with S
  the total solar angular momentum and r, v heliocentric (DE440's
  (1+γ)G/(2c²r³) inside Ω is cancelled by the factor 2 of Eq. 37; DE440 does
  not define v, INPOP21a defines it relative to the Sun). The statement's
  "INPOP21a Eq. 1" therefore stands. Park et al. 2017 Eq. 2 (p. 2, sha256
  24fb2153…2433380b), ϖ̇_LT = −2(1+γ)GS cos i/(c²a³(1−e²)^(3/2)), is the
  orbit-averaged in-plane rate of this acceleration: it is the analytic rate
  check used in the acceptance, not a check of the acceleration's form.
  Decisions for the N-body use (NUM-019): the Sun receives the LT reaction
  (on, the default), and LT applies to all non-Sun bodies.
  NUMERICAL EVIDENCE (WP4 on m3-newtonian-nbody): the implemented R3b
  acceleration (LenseThirring in ferroastro-forces) reproduces Park et al.
  2017 Eq. 2 to 1.25e-6 relative in equatorial geometry (passing NUM-015
  only through its 1e-7 ″/cy absolute floor) and 7.7e-8 relative in the
  real solar-equator geometry (data tier). The rung gives −0.0020184 ″/cy
  (equatorial) and −0.0020148 ″/cy (real geometry), within −0.0020 ± 0.0002.
  G·S = 1.2680765843106158e16 km⁵/s³ from header.440 tokens (S = 1.8999e41
  kg m² s⁻¹), recomputed independently by data_solar_spin_from_fresh_header_440.
  VERIFIED 2026-11-22 (maintainer decision of 2026-11-22, decision record:
  issue #70, taken after the milestone audit of main at
  e86984d: M2's key requirements move to verified).
  Evidence:
  crates/ferroastro-ladder/tests/phy011_lt.rs::lense_thirring_gives_minus_0_0020
  asserts vector PHY011-LT-ANALYTIC-RATE (−0.00202, abs 5e-6) and vector
  PHY011-LT-NUM-RATE (−0.0020 ± 2e-4), with G·S built from the header.440
  constants;
  crates/ferroastro-forces/src/nbody/tests.rs::solar_lense_thirring_equals_the_r3b_form
  checks the form of the acceleration. Both passed in `ci` run 45030787159
  (push to main at e86984d, 2026-11-22; job `rust`, FA_REQUIRE_DATA=1). Issue
  #42 (the along-track effect of LT against de440.bsp in N-body runs) is open;
  it concerns ephemeris residuals (M5), not this rate.
```

### PHY-012 — Rungs N-VEN … N-NEP: single-planet contributions

```yaml
id: PHY-012
title: "Single-planet Newtonian contributions reproduce Park17 Table 3"
status: draft
criticality: high
verification: test
statement: >-
  Each single-planet Newtonian contribution to Mercury's perihelion rate
  (rungs N-VEN through N-NEP) SHALL reproduce the Park17 Table 3 value when
  computed with the Park17 procedure: Mercury mean-orbit frame, 1000–3000 CE
  span, quadratic + periodic fit.
acceptance: >-
  Protocol "report both" (ADR-0014; maintainer decision 2026-10-20,
  confirmed 2026-10-21 against the Park 2017 text, OI-38): both protocols are computed from identical initial conditions
  with the NUM-013 harness and one estimator, Newtonian. ASSERTED (P-remove):
  the contribution of planet X is the rate of the full system minus the rate
  of the full system without X; each value within ±0.005 ″/cy of:
  Venus 277.4176, Earth/Moon 90.8881, Mars 2.4814, Jupiter 153.9899,
  Saturn 7.3227, Uranus 0.1425, Neptune 0.0424. REPORTED, not asserted
  (P-add): Sun + Mercury + X minus Sun + Mercury, printed next to the
  asserted value with its difference from Park17.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 and PHY-012; Park et al.
  2017, AJ 153, 121, Table 3 [P].
parent: ORG-002
related: [NUM-011, NUM-013, CI-009]
notes: >-
  AUTHORITATIVE over NUM-013 for expected values and tolerances of the
  per-planet contributions; NUM-013 is authoritative for the differential-run
  harness that produces them. OI-38 CLOSED 2026-10-21: the maintainer
  confirmed P-remove against the Park 2017 text (Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280;
  Park 2017 §4 p. 5: "the Venus row represents the difference in Mercury's
  precession rate when the mass of Venus is set to zero"; ADR-0014
  Confirmation 2026-10-21). The P-remove assertion is no longer provisional
  once the provisional field is removed from the Park 2017 Table 3 vectors in
  the same PR (#13, ADR-0004 revision 2026-10-21). The choice is still
  post hoc in its order (below), P-add misses stay reported as information,
  and the interaction-row arithmetic remains a post-hoc operational
  definition. HISTORY: before the confirmation, Park's protocol was open and
  the oracle was ill-posed without a fixed protocol: cross terms
  reach 0.0411 (J+S) and −0.0209 (V+E/M), so toggling a planet off from the
  full model versus on from Sun + Mercury can differ by up to ~0.04 ″/cy, 8×
  the tolerance (red-team review 2026-10-14, Journal #9). PROTOCOL CHANGE
  2026-10-20 (maintainer decision; ADR-0014). The protocol written down
  before any run was P-add (Sun + Mercury + X minus Sun + Mercury; this
  requirement's earlier acceptance and the WP14 pre-registration in
  tests/vectors/park2017-table3.toml). P-remove was chosen AFTER the WP14 and
  WP17 results were known, so this choice is post hoc and is stated as such.
  Evidence on m3-newtonian-nbody (crates/ferroastro-diffrun/tests/nightly_phy012.rs::nightly_phy012_park17_table3_newtonian_contributions,
  WP14, re-run identically in the progress review after WP18): P-add missed
  4 of 7 rows: Venus 277.394894 (−0.022706), Earth/Moon 90.869103
  (−0.018997), Jupiter 154.028732 (+0.038832), Saturn 7.365749 (+0.043049);
  within ±0.005 only Mars (−0.002016), Uranus (−0.002898) and Neptune
  (−0.000332). P-remove passes all 7 within 0.0007 ″/cy (largest Earth/Moon
  +0.000695). Four independent integrators (FerroAstro IAS15, REBOUND 5.2.2,
  Mercury6 RA15, Swiftest WHM) give the same P-add Venus value to 2e-8 ″/cy
  through one estimator (WP17 check 4,
  crates/ferroastro-oracle/tests/nightly_oracle_differentials.rs), and two
  independent scipy DOP853 integrations reproduce it to ≤ 1.7e-4 ″/cy
  (progress reviews after WP15 and WP18), so the P-add misses are a protocol difference, not an
  integrator error. Park17 §4 (WP14 notes quote it verbatim) describes rows
  made by setting a GM to zero in the nominal ephemeris, and Park's pair rows
  equal P-remove's joint removal minus the two single removals to
  ≤ 1.2e-4 ″/cy for all six pairs (progress review after WP18, R1; that
  comparison is post hoc). MAINTAINER DECISIONS 2026-10-21 and 2026-11-08
  (#13): those six P-remove cross terms are ASSERTED in Park's sign
  convention at ±5e-4 ″/cy (PARK17-T3-X-*, golden-change). REVERT CONDITION (not triggered; OI-38 closed
  2026-10-21): the P-remove assertion was PROVISIONAL until a maintainer
  confirmed OI-38 against the Park 2017 text; had the text said P-add, the
  assertion would have reverted to P-add and the 4 misses above would have
  been treated as real discrepancies (type:physics-discrepancy). SCOPE
  OF THE GATE: the ±0.005 ″/cy tolerance remains tighter than the protocol
  ambiguity (cross terms up to 0.041 ″/cy), so a pass establishes
  "consistent with Park 2017 under P-remove", not agreement independent of
  the protocol. The OI-38 tick and the vector change (removing the
  provisional/blocked_by "OI-38" fields from the Park rows) land in the same
  PR, never the tick alone (the WP15 review's F13). The tolerance and the expected values are unchanged; the
  protocol SHALL NOT be tuned further to make a test pass. Clemence 1947
  per-planet values are [S] and are not asserted. Journal #5's illustrative
  example used "PHY-012" for the 1PN Schwarzschild advance; that example is
  superseded: the Schwarzschild rung is PHY-004/PHY-005.
```

### PHY-013 — Rung N-SUM: full Newtonian N-body

```yaml
id: PHY-013
title: "Rung N-SUM: full Newtonian N-body rate is 532.30 ″/cy"
status: draft
criticality: high
verification: test
statement: >-
  The full Newtonian N-body rate, including asteroids and cross terms, SHALL be
  reproduced in the Park17 frame. A comparison against Clemence 1947 SHALL be
  shown for information only and SHALL NOT be asserted.
acceptance: >-
  532.30 ± 0.01 ″/cy in the Park17 mean-orbit frame (sum of Park17 rows:
  532.3035 [C]).
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rung N-SUM and PHY-013;
  Park et al. 2017 Table 3; Clemence 1947, Rev. Mod. Phys. 19, 361 [S].
parent: ORG-002
related: [PHY-012, NUM-011]
notes: >-
  Clemence planets-only value 531.5 ± 0.7 (531.504; 531.535 = 5557.18 − 5025.645)
  is [S] until the RMP scan is checked. Clemence's "Earth" probably meant the
  Earth–Moon system with 1947 masses (UNVERIFIED). The Park17 "Mercury" self
  row (0.0050) is included in the sum but its meaning is UNVERIFIED (C6).
  Literature Newtonian values range 526.7–532.4 ″/cy depending on definition
  (Pogossian 2022).
```

### PHY-014 — Rung EIH-FULL: DE440-equivalent physics

```yaml
id: PHY-014
title: "Rung EIH-FULL: DE440-equivalent physics reproduces 575.3093 ″/cy (DE440 J2)"
status: draft
criticality: high
verification: test
statement: >-
  DE440-equivalent physics (EIH N-body with γ = β = 1, solar J2, Lense–Thirring,
  343 asteroids, 30 KBOs and the 36-point KBO ring) SHALL reproduce Park17's
  total secular perihelion rate in the Park17 mean-orbit frame. The 1PN EIH
  acceleration SHALL be evaluated for every moving body (the Sun, planets,
  the Moon, asteroids and KBOs), each with its own 1PN terms, with the sums
  over all bodies (DE440 p. 5; DE430 p. 12).
acceptance: >-
  Run with the DE440 constants (J2 = 2.19614×10⁻⁷), the rate is
  575.3093 ± 0.005 ″/cy. Derivation (maintainer decision 2026-10-15): Park17's
  575.3100 ± 0.0015 used its fitted J2 = 2.25×10⁻⁷; the J2 term is 0.028601 at
  Park's J2 vs 0.027917 at DE440's, Δ = −0.000684 ″/cy (PHY-010), so the
  expected value is 575.3100 − 0.0007 = 575.3093. Run metadata records the J2/S☉
  set. The tolerance is 3× Park's σ plus margin for the DE430-to-DE440 model
  difference.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §1, §2 rung EIH-FULL and
  PHY-014; Park et al. 2017 Table 3; Park et al. 2021 (body set).
parent: ORG-002
related: [NUM-011, NUM-017, NUM-020, CI-007, REF-001, REF-003, PHY-011, PHY-019]
notes: >-
  AUTHORITATIVE tolerance for the 575.31 headline; NUM-011 quotes ±0.01 as the
  estimator-level acceptance. The PHY-014 journal text names "343 asteroids, KBO
  ring"; §4 of the same journal lists 30 KBOs plus the ring, so both are
  included here. Frame pole: α ≈ 280.9876°, δ ≈ 61.4481° (ICRF). Fit model
  B + ϖ̇t + Qt² + 14 periodic terms, Q ≈ −0.04478132 ″/cy². Depends on the R5 EIH
  transcription check (NUM-020) and on asteroid initial conditions (REF-003,
  UNVERIFIED). PHY-014 cannot detect a dropped component smaller than its
  tolerance: LT (−0.0020), N-AST (0.0012) and most cross terms lie inside
  ±0.005. Missing LT is caught by the differential rung PHY-011 and missing
  asteroids by PHY-019, not by PHY-014 (red-team review 2026-10-14, Journal #9).
  The Park17 "Mercury" self row (0.0050) equals the whole tolerance and its
  meaning is UNVERIFIED (OI-09).
  EIH SCOPE AND TRANSCRIPTION (sign-off 2026-10-21; maintainer, Journal #12,
  https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/1#issuecomment-6306718280).
  NUM-020 is signed off for the EIH equation (OI-33 closed; pinned m4-eih
  78d5a4c7fd7141515d3d9aa6bdfa7218624bad81). D1: DE430 p. 12 says "The
  summation is over all bodies: Sun, Moon, planets and asteroids"; DE440
  p. 5 says "the summations are over all bodies". The maintainer chose
  "Match DE440: all bodies", so the 1PN EIH terms apply to every body,
  the Moon, asteroids and KBOs included. This supersedes the Majors-only EIH
  of m4-eih (eih.rs Tier::Major, marked NEEDS HUMAN REVIEW). The ruling on
  #13 (2026-10-21, https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/13#issuecomment-6306750993)
  repeats it: the Moon and asteroids are required, and #17 does not merge
  with a Majors-only EIH. WP22 and WP23 are unblocked on this basis.
```

### PHY-015 — Mandatory metadata on every reported rate

```yaml
id: PHY-015
title: "Every reported ϖ̇ carries frame, epoch, fit span, fit model and constants version"
status: draft
criticality: high
verification: test
statement: >-
  Every reported perihelion rate SHALL carry metadata stating the frame
  (Mercury mean-orbit, J2000 ecliptic, or equinox of date), epoch, fit span,
  fit model and constants version.
acceptance: >-
  A test rejects any rung output missing any of the five metadata fields.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §1 frame notes, caveat C1 and
  PHY-015.
parent: ORG-002
related: [NUM-012, CI-003, PHY-008]
notes: >-
  5599.74 (moving equinox), 577.72 (fixed J2000 ecliptic) and 575.31 (Mercury
  mean-orbit plane) are each correct only in their own frame. NUM-012 adds the
  estimator definition to the label set.
```

### PHY-016 — JPL Horizons cross-check

```yaml
id: PHY-016
title: "Horizons DE441 cross-check of the EIH-FULL rate within 0.01 ″/cy"
status: draft
criticality: high
verification: test
statement: >-
  A fetcher SHALL retrieve DE441 Mercury osculating elements
  (COMMAND='199', CENTER='500@10') or state vectors from the JPL Horizons API
  for at least 500 yr. FerroAstro's EIH-FULL propagation SHALL be compared with
  it after both are put in the same frame and fitted the same way.
acceptance: >-
  |ϖ̇(FerroAstro) − ϖ̇(Horizons)| ≤ 0.01 ″/cy over a ≥ 500 yr span, same frame,
  same fit. The test records the Horizons API version (signature.version) and
  the ephemeris source string.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §6 and PHY-016; JPL Horizons
  API documentation v1.3, https://ssd-api.jpl.nasa.gov/doc/horizons.html.
parent: ORG-002
related: [PHY-014, NUM-011, NUM-014]
notes: >-
  Journal #1's live call (2026-10-14) returned source DE441; Journal #3 lists
  "which DE Horizons uses now" as UNVERIFIED. The recorded source string
  resolves this per run. To compare with Park17, rotate vectors into Mercury's
  mean-orbit frame before forming ϖ. Use μ = GMS + GM1
  (2.9591225740912142×10⁻⁴ au³/d²) when converting state vectors. Rate limits
  are undocumented, so responses are cached.
```

### PHY-017 — Equinox-referred showcase number

```yaml
id: PHY-017
title: "The ≈5600 ″/cy figure is built explicitly from a cited precession model"
status: draft
criticality: high
verification: inspection
statement: >-
  When the 5600 ″/cy-class equinox-referred number is displayed, it SHALL be
  constructed explicitly by adding a cited general-precession model (IAU 2006
  p_A). It SHALL NOT be compared numerically with Clemence's 5599.74 ± 0.41
  beyond that stated uncertainty.
acceptance: >-
  Inspection of the report shows the construction, the cited p_A source and no
  numerical assertion tighter than ±0.41 ″/cy against Clemence.
source: >-
  docs/strategy/journal/01-physics-truth-data.md §1 and PHY-017; Clemence 1947
  [S]; Capitaine, Wallace & Chapront 2003, A&A 412, 567 (Cap03).
parent: ORG-002
related: [NUM-014, PHY-018]
notes: >-
  BLOCKED: the IAU 2006 p_A linear term 5028.796195 ″/cy is UNVERIFIED (search
  snippet only) and Clemence Table II values are [S]. Adding 575.31 and 5028.80
  does NOT reproduce a modern equinox-referred value, because the two refer to
  different planes; that sum must never be used as a test.
```

### PHY-018 — No unverified value becomes a test oracle

```yaml
id: PHY-018
title: "[S] and UNVERIFIED values are confirmed against primary sources before use as oracles"
status: draft
criticality: high
verification: inspection
statement: >-
  Before any value marked [S] or UNVERIFIED in Journal #1 is used as a test
  oracle, it SHALL be confirmed against the primary scan or PDF.
acceptance: >-
  For each such value used in tests/vectors/, the vector entry has
  verified_by set and cites the primary source. Applies at least to Clem47
  Table II, EPM β/γ/J2, Cap03 p_A, IAU 2012 B2 and the GMSDOT units. The
  matching items in OPEN-ITEMS.md are checked off.
source: >-
  docs/strategy/journal/01-physics-truth-data.md PHY-018 and Open items.
parent: ORG-002
related: [NUM-020, TST-002, TST-003]
notes: >-
  Tracked in docs/requirements/OPEN-ITEMS.md.
```

### PHY-019 — Rung N-AST: asteroid differential contribution

```yaml
id: PHY-019
title: "Rung N-AST: asteroid differential contribution reproduces 0.0012 ″/cy"
status: draft
criticality: high
verification: test
statement: >-
  The Newtonian contribution of the DE440 asteroid set to Mercury's perihelion
  rate (rung N-AST) SHALL be computed as a differential run and SHALL reproduce
  the Park17 Table 3 value in the Park17 mean-orbit frame with the Park17 fit.
acceptance: >-
  Protocol as PHY-012 ("report both", ADR-0014): ASSERTED (P-remove) planets
  + asteroid set minus planets; REPORTED (P-add) Sun + Mercury + asteroid
  set minus Sun + Mercury; both Newtonian, from identical initial conditions
  (NUM-013 harness). The asserted differential rate is 0.0012 ± 0.0003 ″/cy.
  This rung gates independently of OI-38, because its protocol dependence is
  about 1% of the tolerance (notes).
source: >-
  docs/strategy/journal/01-physics-truth-data.md §2 rung N-AST; Park et al.
  2017, AJ 153, 121, Table 3 [P]; docs/strategy/journal/09-red-team-review.md
  (PHY-014 finding).
parent: ORG-002
related: [PHY-012, PHY-013, PHY-014, NUM-013, REF-003]
notes: >-
  Added 2026-10-14 after the red-team review (Journal #9): PHY-014's ±0.005
  cannot detect a dropped asteroid set, so this differential rung catches it.
  OI-38 DECOUPLING (maintainer decision 2026-10-20): the earlier text blocked
  this rung on OI-38. Evidence that the protocol does not matter here:
  crates/ferroastro-diffrun/tests/nightly_phy013.rs::nightly_phy013_n_sum_and_asteroid_differential (WP15, re-run identically by
  the WP15 reviewer and the progress review after WP18) gives P-add 0.001242
  and P-remove 0.001245 ″/cy; the protocol dependence of about 3e-6 ″/cy is
  1% of ±0.0003 (progress review after WP15, finding F9; restated in WP16).
  Both values pass. The ±0.0003 tolerance and 0.0012 are unchanged. The
  vector PARK17-T3-ASTEROIDS still carries blocked_by = "OI-38" and cites
  PHY-013/NUM-013 but not this requirement, and the nightly test does not yet
  cite PHY-019 (progress review after WP18, R8); unblocking and citing are
  build-PR work. Initial conditions: the 343 numbered asteroids are placed
  from sb441-n373s.bsp, a DE441 product, because DE440's own asteroid ICs are
  in no pinned product (REF-003 notes; OI-24 still qualifies this rung).
  Which bodies Park's row covers: the WP15 builder re-read Park17 (PDF sha256
  24fb2153…2433380b): its ephemeris has no KBOs (they arrived in DE440), and
  the row's uncertainty "comes from the estimated mass parameters of the 343
  asteroids", which points to the 343 asteroids only; a human reading of that
  text is still pending (OI-24). The KBOs + ring add +0.000019 ″/cy in
  FerroAstro's full model (WP15, reported only).
```

### PHY-020 — Conformal-gravity comparison term (outside the ladder)

```yaml
id: PHY-020
title: "Conformal-gravity comparison term reproduces the analytic Gauss secular rates, default off, never in the ladder"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide Mannheim's weak-field conformal-gravity terms as a
  comparison model (ADR-0016): a Sun-sourced, velocity-independent radial
  acceleration −(γc²/2) r̂ + κc² r with reaction on the Sun,
  γ and κ signed (κ > 0 repulsive, from the −κr² term of the
  Mannheim–Kazanas B), declaring Gauge::StaticWeakFieldPotential, which
  is_relativistic() excludes. The cosmological γ0 SHALL be selectable as
  gamma0_centre = "sun" (added to the Sun-sourced γ) or "uniform" (the
  same acceleration γ0c²/2 on every body along a fixed scenario
  direction), default "uniform" when the term is on. The term SHALL be off
  by default, SHALL carry the label "comparison model" wherever its rates are
  reported, and SHALL never enter the GR ladder, the 575.31 ″/cy total or
  any reference value.
acceptance: >-
  (a) Linear term: a two-body Sun + test-body integration with an exaggerated
  γ, for both signs, gives a secular perihelion rate equal to
  Δϖ = −πγa²√(1−e²)/β per orbit, β = GM☉/c²,
  within the tolerance the test states and justifies from its span and
  integrator floor. (b) Quadratic term: an exaggerated κ > 0 gives
  Δϖ = +3πκa³√(1−e²)/β per orbit (prograde) on
  the same terms. (c) Uniform centring: gamma0_centre = "uniform" with an
  exaggerated γ0 changes the heliocentric rate by 0 within the integrator
  floor. (d) Default off: a scenario without forces.conformal, and the default
  viewer mask, contain no conformal term, and existing scenario digests are
  byte-identical. (e) GR 1PN + this term and EIH + this term assemble without
  FA-E0502. (f) Every reported rate from a model containing the term carries
  the "comparison model" label with the PHY-015 metadata. All of these tests
  are PR-tier; none is #[ignore].
source: >-
  docs/adr/0016-comparison-models.md; #59; relativistic-dynamics#88 (research
  report and physics note, outside this repository). Mannheim & Kazanas 1989,
  ApJ 342, 635 (metric); Mannheim & O'Brien 2012, PRD 85, 124020 (fit
  values, OI-79); Sultana, Kazanas & Said 2012, PRD 86, 084008 (perihelion
  calculation); Fienga et al. 2016, arXiv:1601.00947 (INPOP15a bound).
parent: null
related: [PHY-015, PHY-018, NUM-017, API-004, CI-002]
notes: >-
  Added 2026-11-14 with ADR-0016; maintainer decisions D1–D7 of 2026-11-14
  (Bernard, recorded on #59). This is a comparison model, not a rung: parent
  is null because ORG-002 is the ladder. ORACLES: the acceptance rests only on
  the closed-form Gauss averages above. The fit values γ0 = 3.06e-30
  cm⁻¹, γ* = 5.42e-41 cm⁻¹ per solar mass and κ = 9.54e-54 cm⁻²
  are unverified (OI-79) and are never test oracles (PHY-018, D7). The rates
  use √(1−e²), not the (1−e²)² and (1−e²)³ factors printed by
  Sultana, Kazanas & Said 2012; the rd#88 physics note checked the √ form,
  including its sign, by numerical integration to 0.2 %, and for Mercury the
  printed linear factor differs by about 7 %. β = GM☉/c² uses the Sun's GM
  only, and a is the semi-major axis of the relative orbit. With the reaction
  on the Sun, the relative perturbing acceleration is
  R = −(γc²/2)(1 + m/M☉), and Gauss gives Δϖ = 2πR a²√(1−e²)/μ with the
  two-body μ = G(M☉ + m); the factors (1 + m/M☉) cancel, and the same
  cancellation holds for the κ term. For the massless test body of
  acceptance (a) the two readings coincide; using β = G(M☉ + m)/c² with the
  API γ would be off by m/M☉ (1.7e-7 for Mercury). OI-77's two-body μ
  applies only to the per-orbit → ″/cy conversion (n), not to β. With
  velocity-dependent terms present (EIH, Lense–Thirring) the uniform drift
  enters only at O(v·Δv/c²), so (c) is asserted in a configuration
  with velocity-independent forces. The kbo_ring bodies are fixed and cannot
  receive the uniform field, so (c) would fail beside them; a non-zero
  uniform γ0 with forces.kbo_ring is refused (FA-E1203 at validation,
  FA-E0500 at bind) rather than run. Mercury numbers from the rd#88 notes,
  not yet reproduced in FerroAstro and not oracles: Sun-centred γ0 about
  −0.183 ″/cy (about 60× the INPOP15a bound of 0.0 ± 3.1 mas/cy); uniform
  γ0 about 0; γ* and κ 1e-11 to 1e-12 ″/cy in magnitude, of opposite
  signs (about −3.2e-12 and +9.9e-12). Avoid the token
  "nominal" in identifiers (PHY-003 scan). Implementation is the F2 engine PR
  of #59; the viewer bit is API-004 / ABI v2 in a later PR.
```

### PHY-021 — Proper Time (Gill) comparison model (outside the ladder)

```yaml
id: PHY-021
title: "Proper Time (Gill) comparison model: the PPN (1/2, −1) run and a direct integration of Gill's force law agree at −1/6 of GR, default off, never in the ladder"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL provide the Proper Time framework's gravity kernel as a
  comparison model (ADR-0016, decision D6): Gill's flat-space force law
  a = −(∇V/m)(1 + V/(mc²)) for V = −GM☉m/r, i.e. Newton plus a
  Sun-sourced, velocity-independent, repulsive +(GM☉)² r̂/(c²r³) with
  reaction on the Sun (ProperTimeKernel; the test-particle form
  ProperTimeCentral), declaring Gauge::ProperTimeKernel. The gauge is
  relativistic, because the term replaces the GR 1PN sector: it SHALL be
  refused beside GR 1PN, EIH, the GR effective potential and Lense–Thirring
  (FA-E0502 in the model, FA-E1203 at scenario validation). The term SHALL be
  off by default (forces.proper_time_kernel absent), SHALL carry the label
  "comparison model" wherever its rates are reported, and SHALL never enter
  the GR ladder, the 575.31 ″/cy total or any reference value.
acceptance: >-
  Two independent routes agree. (a) Route 1: the 1PN PPN field at
  (β, γ) = (1/2, −1) (SchwarzschildPpn, HeliocentricSchwarzschild). (b)
  Route 2: a direct integration of Gill's force law (ProperTimeCentral,
  ProperTimeKernel). Each SHALL give a secular perihelion advance equal to
  Δϖ = −πGM☉/(c²a(1−e²)) per orbit, which is −1/6 of the GR 1PN advance
  (the PPN factor (2 + 2γ − β)/3 at (1/2, −1)), and the two SHALL agree with
  each other, within a tolerance the test states and justifies from the
  neglected second-order terms and the integrator floor, on an exaggerated
  two-body configuration (synthetic GM/c², both a test body and a finite
  mass ratio, Mercury-like and high eccentricity) and on the Mercury
  configuration (DE440 initial conditions, ratio to the GR (1, 1) run).
  (c) Default off: a scenario without forces.proper_time_kernel, and the
  default viewer mask, contain no Proper Time term; existing scenario digests
  are byte-identical and the default runs bit-for-bit unchanged. (d) The
  kernel is refused beside the GR switches and assembles beside Newtonian
  terms and the PHY-020 conformal-gravity terms, under IAS15 and WHFast.
  (e) Every reported rate from a model containing the term carries the
  "comparison model" label with the PHY-015 metadata. All of these tests are
  PR-tier; none is #[ignore].
source: >-
  docs/adr/0016-comparison-models.md (decision D6); maintainer approval of
  the PPN (1/2, −1) run and the Proper Time dashboard row (Bernard,
  2026-11-15, plan items F4b/D6); relativistic-dynamics#88 research packages
  research/2026-11-14/ (RD88-A "Bridge A", RD88-B proper-time Hamiltonian on
  a static metric) and the synthesis report "Proper-time Hamiltonian beyond
  the conformally flat sector, and the physical meaning of τ" (2026-11-14,
  §§1, 3, 5; outside this repository). T. L. Gill, "Relativistic Newtonian
  Theory" (manuscript, relativistic-dynamics papers/source/Dual Newtonian
  Theory.tex: H₁, K and the force law). Will 2014, Living Rev. Relativ. 17,
  4, Eq. 65 (PPN perihelion factor). Fienga et al. 2016, arXiv:1601.00947
  (INPOP15a bound).
parent: null
related: [PHY-004, PHY-006, PHY-015, PHY-018, PHY-020, NUM-017, API-004, CI-002]
notes: >-
  Added 2026-11-15. This is a comparison model, not a rung: parent is null
  because ORG-002 is the ladder. BRIDGE A: Gill's H₁ = √(c²π² + (mc² + V)²)
  is exactly the energy of a constant-mass particle on a geodesic of the
  conformally flat metric (1 + V/(mc²))² η = (1 − GM/(rc²))² η, whose Weyl
  tensor vanishes and whose PPN parameters are β = 1/2, γ = −1; this is why
  route 1 is a second, independent computation of the same physics and not a
  fit. Route 2 integrates Gill's K-flow force law in coordinate time: Gill's
  parameter obeys dt/dτ_K = E/(mc²), a constant on each orbit (RD88-B), so
  the orbit and the advance per orbit are the same and only the period is
  rescaled by 1 + O(GM/(ac²)) (about 1e-8 for Mercury). ORACLES: only the
  closed form above (ferroastro_analytic::advance::proper_time_advance,
  one negative 1PN unit πGM/(c²p)). The research value for Mercury,
  −7.163432586 ″/cy (−0.1666666678 of GR 1PN; a = 0.38709893 au,
  e = 0.20563069), is reported, never asserted; FerroAstro's DE440 two-body
  run gives −7.1634 ″/cy with ratio −0.1666667 to its own GR run. The exact
  H₁ advance per orbit, 2π(√(1 − GM/(c²p)) − 1), differs from the first-order
  form at O(GM/(c²p)), 2.6e-8 relative for Mercury. The kernel's γ_P = −1
  also means zero light deflection if light follows the null geodesics of
  the same geometry (a modelling choice; Gill's paper gives no rule for
  light); FerroAstro does not model light. BOUND: against INPOP15a's
  0.0 ± 3.1 mas/cy on a supplementary Mercury advance, replacing GR's
  +42.98 ″/cy by −7.16 ″/cy is a supplementary advance of about −50.1 ″/cy
  relative to GR, and the kernel alone, read as an extra term, −7.16 ″/cy,
  is about 2300× the bound: the model is excluded grossly. The scale-free
  tests use the tolerance 100 x with x = GM/(c²p) ≈ 1e-6, against observed
  deviations ≤ 5e-6. Viewer: toggle bit 13 (API-004 notes). Avoid the token
  "nominal" in identifiers (PHY-003 scan).
```

### PHY-022 — Three-clock diagnostic: metric s, flat SR τ_SR, Gill τ_K (outside the ladder)

```yaml
id: PHY-022
title: "Three-clock diagnostic reproduces the derived GPS, Galileo 5/6 and circular-orbit clock values, opt-in, never in the ladder"
status: draft
criticality: medium
verification: test
statement: >-
  FerroAstro SHALL provide, as an opt-in diagnostic of a propagation, the
  accumulated offsets from coordinate time of three clocks along every
  integrated orbit: the metric proper time s of g = Ω²η, with
  ds/dt = Ω√(1 − v²/c²); the flat special-relativistic proper time τ_SR,
  dτ_SR/dt = √(1 − v²/c²); and Gill's flow parameter τ_K,
  dτ_K/dt = √(1 − v²/c²)/Ω = mc²/H₁; with Ω = 1 + V/(mc²) = 1 − U and
  U = Σ GMⱼ/(rⱼc²) the Newtonian potential depth of the other bodies, so
  that dτ_SR = Ω dτ_K and ds = Ω² dτ_K exactly. The diagnostic SHALL read
  states only: dynamics, default outputs and scenario digests SHALL be
  unchanged. τ_SR and τ_K are comparison readings (excluded as clock rules
  by the redshift tests) and SHALL carry the "comparison model" label
  wherever they are reported; no clock value SHALL enter the GR ladder or
  any reference value.
acceptance: >-
  All values below are DERIVED from the refereed relativistic-dynamics#88
  notes, not observations. (a) GPS: a two-body Earth + satellite
  integration (circular orbit of radius 26 560 km, GM_E =
  398600.4418 km³/s², Newtonian, no J2) over one day, minus an explicit
  equatorial ground clock at R = 6378.137 km in the monopole potential
  GM_E/R, gives, in µs/day for s / τ_SR / τ_K: +38.54129 / −7.109623 /
  −52.76053 with the ground rotating at ω = 7.2921151467e-5 rad/s
  (report: +38.54 / −7.11 / −52.76), and +38.43731 / −7.2136 / −52.86451
  with the ground at rest (report: +38.44 / −7.21 / −52.86).
  SUPPORTED-CLOCK ASSUMPTION: the ground clock obeys the free-particle rate
  formula at its potential and speed (H10 of the rd#88 package); only the
  ground rows depend on it. (b) Galileo 5/6 (a = 27 977 km, e = 0.162): the
  eccentricity-periodic amplitude over one orbit (half peak-to-peak of the
  offset minus its secular trend) is 380.6914 / 190.3457 / 0 ns (report:
  380.7 / 190.3 / 0). (c) Circular orbit, x = GM/(rc²) = (GMω/c³)^(2/3):
  rates (1 − x)^(3/2), (1 − x)^(1/2), (1 − x)^(−1/2), resolved from GR's
  (1 − 3x)^(1/2) for s. (d) Static structure: at rest the redshift
  parameter of Δν/ν = (1 + α)ΔU is α = 0, −1, −2, and in flat space the three
  clocks agree. (e) The propagation output with the diagnostic is
  bit-identical to the output without it. Tolerances are stated and
  justified in tests/vectors/phy022-clocks.toml from the printed precision,
  the integration floor and the order of the expansion. All tests are
  PR-tier; none is #[ignore].
source: >-
  relativistic-dynamics PR #89 (merged 2026-11-15),
  research/2026-11-14/rd88-proper-time-hamiltonian-static-metric/derivation.md
  section 6 (C13–C16; witnesses three-times-h1, circular-rates, gps-table,
  periodic-terms); relativistic-dynamics#88 synthesis report
  REPORT_tau_and_hamiltonian.md sections 2.1 and 2.4 and its notes
  tau_observables.md and tau_meaning_ptpi.md (outside this repository).
  Observational context only: Delva et al. 2018, Phys. Rev. Lett. 121,
  231101, arXiv:1812.03711 (Galileo 5/6 redshift, α = (0.19 ± 2.48)×10⁻⁵);
  Ashby 2003, Living Rev. Relativ. 6, 1, doi:10.12942/lrr-2003-1 (GPS
  relativistic corrections, +38.57 µs/day with J2).
parent: null
related: [PHY-018, PHY-020, NUM-010]
notes: >-
  Added 2026-11-15 on the maintainer's approval (Bernard, plan item 3a of
  rd#88). A diagnostic, not a rung and not a force model: parent is null
  because ORG-002 is the ladder. It follows ADR-0016's rules for comparison
  models (default off, own requirement, "comparison model" label, analytic
  non-fit oracles) without adding a force term. ORDER: the sources state the
  metric clock to first order, ds = √g₀₀ dt/γ; the diagnostic uses the
  exact rates of the Bridge A metric Ω²η, whose g₀₀ = 1 − 2U + U² agrees
  with the static weak-field 1 − 2U to O(c⁻²); the two differ at O(U²),
  (3/2)x² on a circular orbit (4×10⁻²⁰ at GPS). τ_K is evaluated pointwise
  as mc²/H₁ of the state; on an H₁ trajectory that is (mc²/E) dt, constant
  per orbit. On FerroAstro's trajectories (Newtonian, 1PN or EIH) the
  diagnostic is a reading, not a consistency check of H₁ dynamics. The
  scenario-level output (run_with_clocks) integrates on the run's sampled
  states, so its accuracy follows the output cadence and is reported; the
  PR-tier checks integrate on every IAS15 step with Gauss–Legendre
  quadrature. No observed value is an oracle: the redshift measurements
  constrain which clock physical clocks read (s, α = 0), they are not
  reproduced here.
```

### PHY-023 — Opt-in time-varying solar GM under the inferred GMSDOT convention

```yaml
id: PHY-023
title: "Opt-in time-varying solar GM, GM☉(t) linear in TDB, under the inferred DE440 GMSDOT convention; off by default"
status: draft
criticality: medium
verification: test
statement: >-
  The N-body force model SHALL offer, off by default, a time-varying solar
  gravitational parameter GM☉(t) = GM☉(t0)·[1 + k·(t − t0)/(1 Julian year)],
  t in TDB, with the rate k and the reference epoch t0 explicit in a typed
  configuration. A constructor SHALL take k from the DE440 header's GMSDOT
  and t0 = J2000.0 TDB. This convention is INFERRED (OI-04): every doc
  comment, error text and report that names it SHALL say so, and none SHALL
  attribute it to a JPL document. With the option off, every result SHALL be
  bit for bit the one obtained without the option.
acceptance: >-
  (a) Two-body adiabatic law: for a massless body on an initially circular
  orbit about a Sun whose GM changes at a synthetic rate of −1e-6 per Julian
  year, |a·GM/(a0·GM0) − 1| ≤ 1e-11 over 10 Julian years
  (GMSUN-RATE-ADIABATIC-SMA-REL). (b) Data tier, 353-body configuration
  (Sun, 8 planets, geocentric Moon, 343 asteroids; all-body EIH, solar J2,
  solar Lense–Thirring), header.440 initial conditions, 10 Julian years
  against de440.bsp, option on: Mercury's maximum heliocentric residual
  ≤ 1.0 m and Venus's ≤ 5.0 m (GMSUN-RATE-DE440-MERCURY-HELIO-MAX-M,
  GMSUN-RATE-DE440-VENUS-HELIO-MAX-M; provisional on OI-04). (c) Same run,
  option off: Mercury 85.79 ± 15 m
  (GMSUN-RATE-OFF-DE440-MERCURY-HELIO-MAX-M). (d) The term equals the
  Newtonian pull of δGM(t) on every moving non-Sun body to round-off, and a
  time origin other than the propagation's start epoch is refused.
source: >-
  Issue #42 and its investigation of 2026-11-22; maintainer decision of
  2026-11-23 (decision record issue #70, items 9 and 11); OI-04; DE440
  header.440 (GMSDOT, listed without unit, formula or epoch); JPL IOM
  335N-20-01 (Williams & Boggs 2020: "(dMS/dt)/MS, from J2000", about the
  lunar-ranging software).
parent: ORG-002
related: [PHY-002, PHY-018, NUM-009, NUM-019, CI-007, REF-002]
notes: >-
  INFERRED convention (OI-04, open): no public JPL document states the
  formula, the unit or the reference epoch; the bounds of (b) were
  pre-registered (tests/vectors/solar-gm-rate.toml, committed before the
  term). Only the Sun's Newtonian point-mass pull on the moving bodies (Major
  and Minor) uses GM☉(t). The EIH, solar J2 and Lense–Thirring terms, the
  reaction ratios and the relativistic barycentre keep the constant GM☉:
  scaling them changes Mercury by an estimated 3e-6 m, 4e-9 m and 2e-10 m
  over 10 yr, which cannot be measured against de440.bsp. The linear and
  exponential laws differ by about 2e-21 relative over the DE440 span; the
  linear one is used. With the option on the model has no conserved energy
  (NBodyModel::energy_over_g returns None) and the constant-GM momentum sum
  is not conserved. Rust API only (ferroastro_forces::SolarGmRate and
  SolarGmVariation; ferroastro_propagate::de440_inferred_solar_gm_rate): no
  scenario switch selects it. Known limit: the time-origin guard is in
  NBodyPropagator::new only; a generic Ias15, Abm or Irk16 driver started at
  t0 ≠ 0 is not guarded. Build evidence (2026-11-23): (a) 5.8e-15; (b)
  Mercury 0.705 m, Venus 2.999 m; (c) 85.788 m. Tests:
  crates/ferroastro-forces/tests/solar_gm_rate.rs and
  crates/ferroastro-propagate/tests/data_solar_gm_rate_de440.rs. The vectors
  keep their pre-registered requirement lists (PHY-002, CI-007).
```

### PHY-024 — IAU 2006/2000A nutation, CIP and CIO locator (ERFA port)

```yaml
id: PHY-024
title: "IAU 2006/2000A nutation, the NPB matrix, CIP X, Y and the CIO locator s, ported from ERFA 2.0.1"
status: draft
criticality: high
verification: test
statement: >-
  ferroastro-erfa SHALL provide ports from ERFA 2.0.1 (BSD-3-Clause, never
  SOFA) of the IAU 2006/2000A celestial-side Earth-orientation routines:
  the IERS 2003 fundamental arguments (fal03, falp03, faf03, fad03, faom03,
  fame03, fave03, fae03, fama03, faju03, fasa03, faur03, fane03, fapa03),
  nut00a, nut06a, numat, num06a, pn06, pn06a, pnm06a, xy06, s06, xys06a,
  bpn2xy, c2ixys, c2i06a, eors and eo06a, together with any helper they
  call that is not yet ported. Each routine SHALL be generic over Real,
  SHALL follow ERFA's operation order at R = f64, and SHALL meet DEP-009.
  The series coefficient tables SHALL be generated from the pinned ERFA
  source by a script that records the input SHA-256, never typed by hand.
acceptance: >-
  (a) Every listed routine reproduces its t_erfa_c.c reference values
  within ERFA's own vvd tolerance, in f64 and in double-double (vector file
  tests/vectors/erfa-t_erfa_c-earth.toml). (b) Against a pyerfa 2.0.1.5
  golden (tests/goldens/erfa-earth-pyerfa.csv, written by a generator that
  refuses any other pyerfa version and regenerated byte-identically by the
  oracles workflow), the maximum absolute difference over every row, per
  quantity and in both backends, is within its bound: nut06a dpsi and deps
  (PYERFA-NUT06A-MAX-DIFF), xys06a X, Y and s (PYERFA-XYS06A-MAX-DIFF),
  every c2i06a element (PYERFA-C2I06A-MAX-DIFF), every pnm06a element
  (PYERFA-PNM06A-MAX-DIFF) and eo06a (PYERFA-EO06A-MAX-DIFF). The test
  reports rows, comparisons and maxima per quantity. The bounds and the
  row count are pre-registered in the vector PR before any port code and
  are not set here.
source: >-
  ADR-0018 (proposed 2026-12-13); docs/strategy/COVERAGE-MAP.md gap 1 and
  step 3; ERFA 2.0.1 (tag v2.0.1, BSD-3-Clause) and its t_erfa_c.c; IERS
  Conventions (2010), IERS TN 36, chapter 5, as documentation of the
  models only.
parent: null
related: [PHY-025, PHY-026, DEP-009, REF-009, LIC-004]
notes: >-
  Key list of M7 Earth orientation (owner decision of 2026-12-13, ADR-0018
  section 6); no ladder requirement needs Earth orientation, hence parent
  null. The model's accuracy against the real
  Earth (IERS Conventions 2010 chapter 5) and the size of the omitted
  celestial pole offsets dX, dY are TO BE MEASURED or quoted with a
  citation; neither is a pass criterion. Double-double gives arithmetic
  consistency only: the coefficients stay binary64 literals in every
  backend (PORTING.md divergence 2). IAU 2000B, IAU 1980 and the IAU 2000
  precession routines are out of scope (ADR-0018 section 1; OI-82).
```

### PHY-025 — Earth rotation angle, sidereal time and a typed UT1

```yaml
id: PHY-025
title: "ERA, GMST and GST (IAU 2006/2000A) ported from ERFA 2.0.1, with a UT1 time scale obtainable only through explicit EOP"
status: draft
criticality: high
verification: test
statement: >-
  ferroastro-erfa SHALL provide ports from ERFA 2.0.1 of era00, gmst06,
  gst06, gst06a and ee06a, generic over Real and meeting DEP-009.
  FerroAstro SHALL add a UT1 time-scale marker. An Epoch<Ut1> SHALL be
  obtainable from TT or UTC only through an explicit UT1 − UTC value (an
  EOP record or a named "no EOP" value), never implicitly; the Earth
  rotation angle SHALL take Epoch<Ut1>, and sidereal time SHALL take both
  the UT1 and the TT epoch, as ERFA does.
acceptance: >-
  (a) Every listed routine reproduces its t_erfa_c.c reference values
  within ERFA's vvd tolerance, in f64 and in double-double. (b) Against
  the pyerfa 2.0.1.5 golden of PHY-024, the maximum absolute differences
  of era00 (PYERFA-ERA00-MAX-DIFF), gmst06 (PYERFA-GMST06-MAX-DIFF), gst06a
  (PYERFA-GST06A-MAX-DIFF) and ee06a (PYERFA-EE06A-MAX-DIFF) are within
  their bounds in both backends. (c) Self-consistency, not parity: gst06a
  equals era00 − eo06a, normalised with anpm, within ERFA-GST-ERA-EO-MAX at
  every golden row. (d) For synthetic UT1 − UTC values chosen by the golden
  generator, at UTC instants from 1972 to the generator's last leap second,
  FerroAstro's UTC → UT1 conversion (leap seconds from hifitime) matches
  pyerfa's utcut1 within PYERFA-UT1-MAX-DIFF. (e) trybuild compile-fail
  cases (API-001): passing an Epoch<Utc> or an Epoch<Tt> where an
  Epoch<Ut1> is required does not compile. All bounds are pre-registered in
  the vector PR before any port code.
source: >-
  ADR-0018 (proposed 2026-12-13); ERFA 2.0.1 (BSD-3-Clause) and its
  t_erfa_c.c; IERS Conventions (2010), IERS TN 36, chapter 5, as
  documentation only.
parent: null
related: [PHY-024, PHY-026, PHY-027, DEP-009, DEP-010, REF-009, API-001]
notes: >-
  Key list of M7 (ADR-0018 section 6). eraDat, utcut1 and
  ut1utc are not ported: UTC and leap seconds stay with hifitime
  (ADR-0003, DEP-010), and the pyerfa utcut1 column is an oracle only.
  Derived scale, not a bound: 1 ms of UT1 error is about 15 mas of Earth
  rotation, about 0.46 m at the equator.
```

### PHY-026 — Polar motion and the typed GCRS ↔ ITRS chain

```yaml
id: PHY-026
title: "Polar motion, TIO locator and the CIO-based GCRS ↔ ITRS rotation, ported from ERFA 2.0.1 and exposed as typed frames"
status: draft
criticality: high
verification: test
statement: >-
  ferroastro-erfa SHALL provide ports from ERFA 2.0.1 of sp00, pom00,
  c2tcio, c2teqx and c2t06a, generic over Real and meeting DEP-009.
  ferroastro-frames SHALL provide typed rotations between new frame markers
  Gcrs, Cirs, Tirs and Itrs, and the composed GCRS ↔ ITRS rotation, taking
  an Epoch<Tt>, an Epoch<Ut1> and an EOP record (xp, yp, and optional
  celestial pole offsets dX, dY applied as X + dX, Y + dY before c2ixys).
  Going from Icrf to Gcrs SHALL be an explicit, named axes relabel whose
  documentation states that it ignores the relativistic BCRS → GCRS
  transformation; there SHALL be no implicit conversion between them.
acceptance: >-
  (a) Every listed routine reproduces its t_erfa_c.c reference values
  within ERFA's vvd tolerance, in f64 and in double-double. (b) Against
  the pyerfa 2.0.1.5 golden of PHY-024, with synthetic xp, yp, UT1 − UTC,
  dX and dY chosen by the generator (no IERS data), the maximum absolute
  differences of sp00 (PYERFA-SP00-MAX-DIFF), every pom00 element
  (PYERFA-POM00-MAX-DIFF), every c2t06a element (PYERFA-C2T06A-MAX-DIFF)
  and every c2ixys element with the offsets applied
  (PYERFA-C2IXYS-DXDY-MAX-DIFF) are within their bounds in both backends.
  (c) Self-consistency, not parity: the CIO-based route
  (c2tcio(c2i06a, era00, pom00)) and the equinox-based route
  (c2teqx(pnm06a, gst06a, pom00)) agree element by element within
  ERFA-C2T-CIO-EQX-MAX. (d) An ITRS → GCRS → ITRS round trip through the
  typed API returns the input within GCRS-ITRS-ROUNDTRIP-F64-MAX in f64 and
  GCRS-ITRS-ROUNDTRIP-DD-MAX in double-double. (e) trybuild compile-fail
  cases (API-001): an Itrs vector passed where Gcrs or Icrf is required,
  and an Icrf vector passed where Gcrs is required, do not compile. All
  bounds are pre-registered in the vector PR before any port code.
source: >-
  ADR-0018 (proposed 2026-12-13); ERFA 2.0.1 (BSD-3-Clause) and its
  t_erfa_c.c; IERS Conventions (2010), IERS TN 36, chapter 5, as
  documentation only.
parent: null
related: [PHY-024, PHY-025, PHY-027, DEP-009, REF-009, API-001]
notes: >-
  Key list of M7 (ADR-0018 section 6). Out of scope:
  sub-daily EOP corrections (ocean tides, libration), rotating-frame
  velocities (LOD, Earth angular velocity), the relativistic BCRS → GCRS
  coordinate transformation, and typed true-of-date or mean-of-date frames
  (their matrices exist as ERFA-level functions only). Whether the axes
  relabel is acceptable is OI-85.
```

### PHY-027 — Earth orientation parameters: pinned ingestion and interpolation

```yaml
id: PHY-027
title: "IERS EOP C04 ingested from a SHA-256-pinned, never-committed file; UT1 − TAI interpolation; refusal outside the table"
status: draft
criticality: high
verification: test
statement: >-
  FerroAstro SHALL read Earth orientation parameters (xp, yp, UT1 − UTC,
  LOD, dX, dY) from the IERS EOP C04 series, listed in
  tests/data/MANIFEST.toml with its URL and SHA-256 pin, fetched on demand
  into the data cache, and never committed to git or bundled in a released
  artifact while the IERS redistribution terms are unconfirmed. It SHALL
  interpolate UT1 as UT1 − TAI, never as UT1 − UTC across a leap second,
  using a scheme fixed in the vector PR before code. It SHALL refuse an
  epoch outside the table's span with a stable FA-Exxxx error and SHALL NOT
  extrapolate. No test SHALL access the network.
acceptance: >-
  (a) A synthetic fixture in the C04 column layout, with values written by
  FerroAstro (no IERS data), parses to the exact decimal values it holds
  (EOP-NODE-EXACT). (b) On a synthetic table sampled from a polynomial of
  the degree the chosen scheme reproduces exactly, interpolation at
  off-node epochs returns the polynomial within EOP-INTERP-POLY-MAX.
  (c) Across a leap second in a synthetic table, the interpolated UT1 is
  continuous within EOP-UT1-LEAP-CONTINUITY-MAX. (d) Epochs before the
  first and after the last node are refused with the documented error
  code. (e) Data tier: with the pinned C04 file from the cache, every
  tabulated node reproduces the file's values exactly, and interpolated
  values at off-node epochs match the independent oracle chosen in the
  vector PR within EOP-ORACLE-INTERP-MAX; the test skips with a message
  when the file is absent and fails when FA_REQUIRE_DATA=1. (f) A file
  whose SHA-256 differs from its pin is refused. All bounds are
  pre-registered in the vector PR before code.
source: >-
  ADR-0018 (proposed 2026-12-13); ADR-0009 (data pins); LIC-003 and
  DEP-017 (data never committed or bundled while terms are unconfirmed;
  the DEP-017 notes record IERS EOP terms as UNVERIFIED); IERS EOP C04
  product description (to be cited with its version in the vector PR).
parent: null
related: [PHY-025, PHY-026, DEP-017, LIC-003, REF-001]
notes: >-
  Key list of M7 (ADR-0018 section 6). EOP ingestion is FerroAstro code,
  not an ERFA port: ERFA takes EOP as arguments. The C04 file is updated
  continuously; the pin names a dated snapshot kept in the CI data cache
  (owner decision of 2026-12-13). The IERS redistribution terms stay on the
  legal track (DEP-017). OI-83 closed 2026-12-28: C04 for validation;
  finals2000A for the ISS viewer (ADR-0023 amendment). The oracle (Orekit
  13.1.9 or astropy; OI-84) and the interpolation scheme (linear or 4-point
  Lagrange) are chosen in the vector PR. Proposed home: a
  new std crate, ferroastro-eop, layer fixed in tools/check_layers.py by
  its PR. hifitime's UT1 support is not used.
```

### PHY-028 — DE440 Earth and lunar gravity fields, Earth pole and solar radiation pressure (translational, M5)

```yaml
id: PHY-028
title: "DE440 extended-body translational terms for Earth and Moon: Earth zonals J2–J5, lunar field to degree and order 6, Earth pole model, SRP on Earth and Moon; off by default"
status: draft
criticality: high
verification: test
statement: >-
  The N-body force model SHALL offer, off by default, the DE440 extended-body
  translational terms of Park et al. 2021: (a) Earth's zonal harmonics J2…J5,
  with the time dependence of J2 the DE440 header carries, interacting with
  the point masses of the Moon, Sun, Mercury, Venus, Mars, Jupiter and Saturn
  (§3.2, Eqs. 28–29); (b) the lunar gravity field to degree and order 6, in
  the lunar mantle (principal-axis) frame, interacting with the point masses
  of Earth, Sun, Mercury, Venus, Mars, Jupiter and Saturn, with the
  degree-2 coefficients supplied by PHY-030 when it is on; (c) the indirect
  (reaction) acceleration of every point mass in (a) and (b) (Eq. 29);
  (d) Earth's pole from the Vondrák et al. 2011 long-term precession, the
  18.6-yr nutation term and the frame offsets of §2.5 (Eqs. 20–26); (e) solar
  radiation pressure on Earth and on the Moon (§3.5, Eqs. 40–41). Constants
  SHALL come from PHY-031. With the option off, every result SHALL be bit for
  bit the one obtained without it.
acceptance: >-
  Bounds pre-registered in tests/vectors/ before the code is run (ADR-0004);
  numbers to be measured, none set here. (1) For every degree n = 2…5, the
  zonal acceleration at sampled positions equals an independent closed-form
  expression to a pre-registered relative bound. (2) The Earth-zonal and
  lunar-field accelerations at sampled body-frame positions agree with
  Orekit 13.1.9's spherical-harmonic attraction for the same coefficients
  (REF-006) within a pre-registered bound. (3) The direct and indirect
  figure accelerations conserve total linear momentum (Σ GM·a = 0) to a
  pre-registered multiple of round-off. (4) Earth's pole matches the
  Vondrák 2011 expressions (paper or the DEP-009 ERFA port) within a
  pre-registered angle. (5) With the option off, the existing data-tier and
  ladder digests are byte-identical. (6) The SRP acceleration equals the
  closed form of Eqs. 40–41.
source: >-
  ADR-0019 D1 rows 1–4; Park et al. 2021, AJ 161, 105, §2.5 (Eqs. 20–26),
  §3.2 (Eqs. 28–29), §3.5 (Eqs. 40–41); Folkner et al. 2014, IPN PR 42-196,
  §III.B; COVERAGE-MAP gap 4.
parent: ORG-002
related: [PHY-029, PHY-030, PHY-031, PHY-032, PHY-014, NUM-008, REF-006, DEP-009]
notes: >-
  Scope set by ADR-0019 (proposed). DE430 (Folkner 2014 §III.B) used Earth
  zonals through degree 4 and bodies through Jupiter; DE440 (Park 2021)
  uses degree 5 and adds Saturn. The header lists lunar coefficients to
  degree 9, but those above degree 6 are zero in DE440 and Park 2021 states
  degree and order 6. Earth tesserals, solar J3/J4 and figure interactions
  with other bodies are out of scope (ADR-0019 D1). The J2 time dependence
  uses J2EDOT and J2ET2, whose convention (epoch, unit, form) is INFERRED
  (OI-88) and never an oracle. M5 key requirement (owner decision
  2026-12-13, ADR-0019 Q1). The figure–figure force question is OI-90. The lunar-field orientation needs the
  mantle Euler angles: from PHY-030 when on, or from the DE440 libration
  item in the kernel-driven diagnostic only (ADR-0019 D1 stage 1), which is
  never reported as the reproduction.
```

### PHY-029 — Earth tides acting on the Moon, with time delays (M5)

```yaml
id: PHY-029
title: "Acceleration of the Moon from tides raised on Earth by the Sun and the Moon, DE440 time-delay model; off by default"
status: draft
criticality: high
verification: test
statement: >-
  The N-body force model SHALL offer, off by default, the DE440 acceleration
  of the Moon from tides raised on Earth by the Sun and by the Moon (Park et
  al. 2021 §3.3, Eqs. 35–36), with the degree-2 Love numbers k20,E, k21,E,
  k22,E, the orbital time lags τ′j (j = 0, 1, 2) and the rotational time
  lags τj (j = 1, 2; τ0 = 0), applied to the geocentric Moon with the
  (mE + mM)/mE factor so that it does not move the Earth–Moon barycentre.
  The lagged geometry SHALL be computed as ADR-0019 D3 decides (Taylor
  expansion about the current epoch, negative lags included). With the option
  off, every result SHALL be bit for bit the one obtained without it.
acceptance: >-
  Bounds pre-registered before the measured run; numbers to be measured.
  (1) With all lags zero, the tidal acceleration equals the gradient of the
  static degree-2 tidal potential to a pre-registered bound. An isolated
  Earth–Moon run with this term conserves energy and total angular momentum
  to a pre-registered bound. (2) With DE440 lags, the secular transfer has
  the sign of lunar recession (da/dt > 0). (3) The Taylor-expanded lagged
  geometry agrees with a two-pass reference (exact lagged states from stored
  dense output) within a pre-registered fraction of the lag effect
  (ADR-0019 D3). (4) The Earth–Moon barycentre's acceleration is unchanged by
  the term to round-off. (5) Option off: byte-identical digests.
  (6) Run with the DE430 header constants (product de430-header), the
  measured tidal acceleration in lunar mean longitude and the recession rate
  are reported against Folkner et al. 2014 p. 15 (−25.82 ± 0.03 ″/cy²,
  38.08 ± 0.04 mm/yr), with a tolerance pre-registered from Folkner's stated
  conversion uncertainty (up to 0.5 %) and the extraction method.
source: >-
  ADR-0019 D1 row 5 and D3; Park et al. 2021 §3.3 (Eqs. 35–36); Folkner et
  al. 2014 §III.C and Table 10; Williams & Boggs 2020, JPL IOM 335N-20-01 §4
  (five terrestrial tidal time delays).
parent: ORG-002
related: [PHY-028, PHY-030, PHY-031, PHY-032, NUM-008]
notes: >-
  The DE440 header names map to symbols by INFERENCE (ADR-0019 D4): TAUE0…2 →
  τ′0…2 (orbital, days), TAUER1/2 → τ1/2 (rotational, days), K2E0…2 →
  k20…22,E, from the identity of DE430 header values with Folkner 2014
  Table 10, except TAUE1 (OI-86). Earth's rotation rate in Eq. 35 is
  not given numerically by the sources (OI-87); the rotational-lag part is not
  asserted until that is resolved. M5 key requirement (owner decision
  2026-12-13, ADR-0019 Q1). Clause (6) uses the pinned DE430 header (owner
  decision 2026-12-13, ADR-0019 Q5). Park 2021 gives no DE440 value for the
  tidal acceleration; Folkner's DE430 values apply only to a run with DE430
  constants, and they are a model property, not an observation.
```

### PHY-030 — Integrated lunar mantle and core orientation with figure torques and lunar tides (M5)

```yaml
id: PHY-030
title: "Lunar libration: mantle and core Euler angles and angular velocities integrated with the orbits, DE440 torque and distortion model; off by default"
status: draft
criticality: high
verification: test
statement: >-
  The propagator SHALL offer, off by default, the DE440 lunar rotation model
  of Park et al. 2021 §2.4 and §4. Its parts: (a) the mantle Euler angles
  (φm, θm, ψm) and the core Euler angles (φc, θc, ψc), integrated as
  second-order variables in the same system as the orbits (ADR-0019 D2),
  with the angular velocities from Eqs. 12–18; (b) the mantle and core
  angular-velocity equations of §4.1, including geodetic precession;
  (c) torques from the lunar figure on the point masses of Earth, Sun,
  Mercury, Venus, Mars, Jupiter and Saturn (Eq. 56), from the lunar figure
  on Earth's J2 (Eq. 57), and between core and mantle (Eq. 58); (d) the
  undistorted inertia from β_L, γ_L and the undistorted J2,M, and the core
  inertia from α_c and f_c (§4.2); (e) the mantle inertia distorted by Earth
  and by spin, with Love number k2,M and lag τm (Eqs. 54–55); and (f) the
  resulting time-varying lunar degree-2 coefficients (Eqs. 30–34), supplied
  to PHY-028's lunar field. Initial angles and angular velocities SHALL come
  from header.440 (PHY-031). With the option off, every result SHALL be bit
  for bit the one obtained without it.
acceptance: >-
  Bounds pre-registered before the measured run; numbers to be measured.
  (1) Euler-angle ↔ rotation-matrix ↔ angular-velocity round trips (Eqs.
  8–18) hold to a pre-registered multiple of round-off. (2) A torque-free
  axisymmetric rigid Moon (core and distortion off) precesses at the
  closed-form free-precession rate. (3) An isolated Earth–Moon system with
  all lags, core–mantle friction and geodetic precession off conserves
  total angular momentum (orbital + mantle + core) and energy to
  pre-registered bounds. (4) Orientation-only diagnostic: with the orbits
  taken from de440.bsp, the integrated angles agree with the DE440
  libration item within a pre-registered bound over a pre-registered span.
  (5) The lagged geometry passes the two-pass check of ADR-0019 D3. (6) In
  ephemeris mode, the mixed and all-double-double runs differ in the
  libration angles by less than a pre-registered bound over a
  pre-registered span (ADR-0019 D6). (7) Option off: byte-identical
  digests.
source: >-
  ADR-0019 D1 rows 6–8, D2, D3; Park et al. 2021 §2.4 (Eqs. 8–18), §3.2
  (Eqs. 30–34), §4 (Eqs. 42–58); Folkner et al. 2014 §IV and Tables 7 and
  11.
parent: ORG-002
related: [PHY-028, PHY-029, PHY-031, PHY-032, NUM-002, NUM-007, CI-010]
notes: >-
  Lunar tides (the tides raised on the Moon by Earth) enter the dynamics
  through clauses (e) and (f): DE440 has no separate lunar-tide force. The
  angle form is singular at sin θ = 0; θm and θc stay far from it, and a
  guard with an FA-E code refuses the state below a threshold set with the
  code. Open (ADR-0019): the value or definition of the lunar mean motion n
  in Eq. 54 (OI-87); whether the header's C21M, S21M, S22M and C22M enter, or
  only the tensor-derived degree-2 values (OI-88); PSIDOT (OI-88); the
  empirical LLR libration terms (OI-89, out of scope unless shown in DE440).
  DE440 includes core–mantle damping (KVC); DE441 omits it and is out of
  scope. M5 key requirement (owner decision 2026-12-13, ADR-0019 Q1).
```

### PHY-031 — Provenance of the Earth and lunar model constants

```yaml
id: PHY-031
title: "Every Earth and lunar model constant read from header.440 or a cited paper, with symbol, unit and provenance; inferred mappings labelled"
status: draft
criticality: high
verification: test
statement: >-
  Every constant used by PHY-028, PHY-029 and PHY-030 that header.440
  GROUP 1041 holds SHALL be read at run time from the SHA-256-pinned header
  (REF-002). Its name, symbol, unit, citation and unit basis SHALL be
  catalogued, without a value, in
  crates/ferroastro-constants/data/de440-metadata.toml. A mapping from header
  name to symbol or unit that no source states SHALL be marked inferred
  there and in every doc comment and report that names it. Constants not in
  the header SHALL come from a cited paper (page and equation) via a
  tests/vectors/ entry with provenance. A value no source gives SHALL NOT be
  supplied by hand: the term that needs it is refused with an FA-E code
  until it is resolved.
acceptance: >-
  (1) The metadata-consistency test covers every header name the model reads
  (at least PHI…PSIC, RE, J2E…J5E, J2EDOT, J2ET2, K2E0…K2E2, TAUE0…TAUE2,
  TAUER1, TAUER2, ROTEX, ROTEY, DROTEX, DROTEY, AM, K2M, TAUM, LBET, LGAM,
  IFAC, COBLAT, KVC, J2M and the lunar C/S coefficients to degree 6) and
  fails when the model reads a name without metadata. (2) No header value is
  committed (scan, as for REF-002). (3) Entries whose basis is the DE430
  value identity with Folkner 2014 Tables 7, 10 and 11 carry inferred = true
  and cite the open question until the maintainer accepts the mapping.
  (4) Constructing a term that needs an unresolved value (OI-87) fails
  with its FA-E code. (5) A data-tier test reads the pinned DE430 header
  (product de430-header) and checks the recorded name-to-symbol mapping
  against Folkner 2014's printed values, reporting TAUE1 under OI-86. Like
  the header.440 tests, it skips with a message when the file is absent
  and fails instead when FA_REQUIRE_DATA=1 (docs/standards/testing.md
  item 9).
source: >-
  ADR-0019 D4; REF-002; #22 (no committed header values); Folkner et al.
  2014 Tables 7, 10, 11 (pp. 49–51); Park et al. 2021 §§2.5, 3.5;
  Williams & Boggs 2020, JPL IOM 335N-20-01.
parent: PHY-002
related: [REF-002, PHY-002, PHY-018, PHY-023, PHY-028, PHY-029, PHY-030]
notes: >-
  Evidence for the inferred mapping (ADR-0019 D4): the DE430 header
  (header.430_229, sha256 6dbc92bf…5d4f4ac8, pinned as product
  de430-header by owner decision 2026-12-13, ADR-0019 Q5) equals Folkner 2014's printed values for the lunar angles and
  rates, the Earth Love numbers and lags, the frame offsets and rates, and
  the lunar parameters β_L, γ_L, k2,M, τM, α_c, f_c and k_v/C_T. The
  exception is TAUE1, which differs from Table 10's τ′1 by a factor of 10
  (OI-86). J2ET2 is absent from DE430; Williams & Boggs 2020 §1 calls it "a
  t2 term to the Earth's J2", without epoch or unit (OI-88). Like GMSDOT
  (OI-04), inferred conventions are never test oracles (PHY-018). M5 key
  requirement (owner decision 2026-12-13, ADR-0019 Q1).
```

### PHY-032 — Published DE440 lunar and Earth reproduction residuals with component ablation (M5)

```yaml
id: PHY-032
title: "M5 report: geocentric Moon, Earth and libration residuals against DE440 over 1550–2650, with a per-component ablation, from header initial conditions"
status: draft
criticality: high
verification: test
statement: >-
  The CI-007 reproduction report SHALL include, for a run from header.440
  initial conditions with PHY-028, PHY-029 and PHY-030 on: the geocentric
  Moon's position residuals against de440.bsp (radial, along-track, normal;
  maximum and RMS); Earth's and the Earth–Moon barycentre's barycentric
  residuals; and the lunar libration-angle residuals against the DE440
  libration item (as angles and as displacement at the lunar reference
  radius); over 1550–2650. It SHALL also include an ablation table in which
  each in-scope component of ADR-0019 D1 is switched off in turn. No DE440
  output SHALL enter the dynamics of the reported run.
acceptance: >-
  (1) The libration reader reproduces testpo.440's libration points within
  testeph's threshold (|Δ| < 1e-13), and agrees with the NAIF lunar binary
  PCK moon_pa_de440_200625.bpc (product naif-moon-pa-de440-bpc) as read by
  jplephem 2.24, within a pre-registered bound. (2) Short-span runs
  (10 and 100 Julian years from JDEPOC) assert regression bounds that are
  pre-registered in tests/vectors/ before the full-span run. (3) The
  full-span report with the ablation table is published as CI-007's
  release asset. Its residual values are reported, not asserted, because
  M5's exit criterion and CI-007 set no residual threshold. (4) A run
  configuration that reads DE440 output into the dynamics is refused or
  labelled "kernel-driven diagnostic" in every output. (5) The ablation
  table's structure is asserted. It has exactly one row per in-scope
  component of ADR-0019 D1 (rows 1–8), each naming its component, and a
  missing, extra or duplicate row fails. (6) Each ablation run differs from
  the baseline in the geocentric-Moon or libration residuals by more than
  a round-off bound pre-registered in tests/vectors/ before the runs; a
  row at or below that bound fails, so a no-op switch is caught. (7)
  Switching a component off and back on reproduces the baseline bit for
  bit. If bitwise identity is shown not to be achievable for a component,
  the test asserts a tolerance pre-registered and justified in the vector.
  Numbers in (5)–(7) are to be measured; none is set here.
source: >-
  ADR-0019 (success measure and residual budget); ROADMAP M5 exit criterion
  ("Residuals vs de440.bsp over 1550–2650 published"); MISSION rung 9;
  CI-007; REF-001; REF-004.
parent: ORG-002
related: [CI-007, CI-010, REF-001, REF-004, PHY-023, PHY-028, PHY-029, PHY-030, NUM-024]
notes: >-
  No accuracy target is claimed. ADR-0019 "Risks and the residual budget"
  records what the sources allow: DE440 and DE441 Moon differ by ~10 m at
  100 yr, growing quadratically (JPL planets README 2020-12-21), so small
  model differences grow toward the span ends. A derived order-of-magnitude
  estimate is several km at the Moon for a 0.5 % tide difference at 2650,
  and the Earth inherits about 1/82 of a geocentric-Moon error. The planets'
  own open residuals (#42: Mars, Saturn; OI-24) are reported separately.
  M5 key requirement: owner decision 2026-12-13 (ADR-0019 Q1). The NAIF
  lunar PCK is pinned by owner decision 2026-12-13 (ADR-0019 Q8). The wall-time
  comparison (NUM-024) states which force model was timed.
```
