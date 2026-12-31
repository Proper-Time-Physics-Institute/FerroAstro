<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Coverage map: reference libraries against FerroAstro and ferro-fidelity

A planning document for the rest of the rebuild named in [MISSION.md](MISSION.md). It sets out what
Orekit (Java) and the Fortran/C astrodynamics and numerics stack provide, and how much of that
FerroAstro and ferro-fidelity cover today. It is a snapshot of `origin/main` of both repositories
on 2026-12-13 (FerroAstro `6730afa`, ferro-fidelity `a4a9359`). It changes no requirement, milestone or
ADR. The order in the last section is a **suggestion**. Scope decisions belong to the maintainer.

At this snapshot neither repository ported Orekit or the Fortran numerics. Both were clean-room
reimplementations checked against oracles run from files and against pre-registered vectors (ADR-0004,
ADR-0009), and the one port was `ferroastro-erfa`, from ERFA 2.0.1 (C, BSD-3-Clause; DEP-009). On
2026-12-18 the founder decided on a full port of Orekit 14.0 into new `ferroastro-*` crates, as a lane
next to the roadmap, and accepted [ADR-0021](../adr/0021-orekit-port.md) the same day (plan in
[OREKIT-PORT-PLAN.md](OREKIT-PORT-PLAN.md)). The statuses below are unchanged by that decision and
describe the snapshot: an "Out of scope" row, including one that cites the MISSION non-goal
"Earth-satellite operations", is out of scope for the Mercury ladder and in scope for the port lane. The reference capabilities
below come from public feature lists and user guides only (see [Sources](#sources)), at planning
granularity. They do not list every class or routine.

## Summary

- **Covered well, for the mission's own scope:** the time scales TAI/TT/TDB/TCB/TCG/UTC, IAU 2006
  precession and ecliptic frames, reading JPL SPK types 2 and 3, the solar-system N-body dynamics
  (Newtonian, EIH 1PN with PPN β/γ, solar J₂ and Lense–Thirring, geocentric Moon), and four
  integrator families (IAS15, ABM 8–14, Gauss–Legendre IRK16, WHFast with correctors). Most of
  them are generic over `Real` (f64 or double-double; DEP-007). All of these are checked
  against REBOUND/REBOUNDx, Orekit, pyerfa, jplephem or analytic oracles.
- **ferro-fidelity** covers QUADPACK QAG/QAGI-class adaptive Gauss–Kronrod (no QAGS extrapolation),
  plus tanh–sinh, and the bracketing root finders. It also has the special functions FerroAstro needs (Carlson/Legendre elliptic, erf,
  Γ) and dense weighted least squares with covariance (QR, Cholesky). The small symmetric
  eigen-solver, the FFT and the RNG are planned (ROADMAP steps 7.6, 8, 9).
- **Largest gaps against the mission statement** ("rebuilds … SOFA/ERFA, ODEPACK-era integrators, JPL
  ephemeris tooling … and Orekit"):
  1. Earth orientation: no nutation (IAU 2000A/B, 2006/2000A), no CIO/CIP, ERA, GMST/GAST, polar
     motion or EOP ingestion, so no ITRS/GCRS chain. This is the largest SOFA/ERFA family not yet
     ported, and every Earth-observer or Earth-fixed use depends on it.
  2. A general-purpose ODE layer: no embedded Runge–Kutta (Dormand–Prince 5(4)/8(5,3)), no
     Bulirsch–Stoer, no variable-order Adams. There is also no stiff solver (BDF/LSODE-class) and no
     variational equations or state-transition matrix (only the NUM-025 stretch names them). The
     existing integrators are specialised for the ladder. A starting point exists: the DOP853
     8th-order tableau is already ported in `ferroastro-abm/src/dp8.rs`, but crate-private, fixed-step
     and without an error estimate, as the NUM-002 start-up.
  3. Nonlinear least squares and solving nonlinear systems (MINPACK `lmder`/`hybrd` class), the
     numerical core of orbit determination and of fitting an ephemeris. Nothing is planned in either
     repository.
  4. Gravity fields beyond J₂: no spherical-harmonic field (degree and order n, normalised associated
     Legendre functions), no body tides, no figure–figure or lunar libration. The DE440-class part
     (Earth and lunar zonal harmonics, Earth and lunar tides, lunar libration and figure torques) lies
     inside M5; general spherical-harmonic fields do not.
     *Update 2026-12-13:* ADR-0019 (proposed) scopes this M5 part, with requirements PHY-028…PHY-032.
  5. The Orekit propagation framework: no unified propagator interface, no event-detector catalogue
     beyond perihelion passages, no orbit types besides Keplerian/Cartesian (equinoctial, circular),
     and no covariance propagation.
  6. JPL tooling beyond SPK 2/3: no SPK writer and no types 1/21 (difference lines), 13/9
     (Hermite/Lagrange), 20 or 14. There is no binary-PCK or text-kernel support, and lunar libration
     angles are not read from the DE file.
  7. Astrometry (SOFA `atci13`/`atco13` family: aberration, light deflection, apparent places,
     refraction, star catalogue conversions). Not planned anywhere yet.
  8. Linear algebra beyond least squares: no LU, SVD or general (non-symmetric) eigen-solver, and no
     matrix functions. Only a small symmetric Jacobi solver is planned.
- **Out of scope by decision:** Earth-satellite operations (SGP4/TLE, ground stations) are a MISSION
  non-goal. Fitting an ephemeris to observations is a MISSION non-goal for now (the "Later" row of
  ROADMAP.md). ferro-fidelity ADR-0001 keeps astrodynamics, Kepler solvers, Taylor integrators and
  the Park-2017 estimator out of ferro-fidelity.
- **Which gaps lie inside the current mission:** the M5 parts of gaps 4 and 6 (DE440-class lunar and
  Earth physics, libration angles, an SPK writer for publishing the reproduction). Everything else in
  gaps 1–8 matters only as far as the maintainer widens the mission beyond the ladder and DE440
  reproduction; no decision excludes it either. The table rows say which case applies.

## Legend

| Status | Meaning |
|---|---|
| **Done** | Code on `main` with tests citing a requirement (the requirement itself may still be `draft`; see `docs/requirements/TRACE.md`) |
| **Partial** | Part of the capability is on `main`, or a clause of its requirement is measured as unmet (a registered known failure); the remark says which. A clause only deferred to a later milestone is noted in the remark and leaves the row Done |
| **Planned** | Named in a roadmap, requirement or issue, which is cited; no code yet |
| **Gap** | No requirement, roadmap row or issue names it. "Gap (outside the current mission; no decision)" marks capabilities the mission does not need but no decision excludes |
| **Out of scope** | Excluded by a cited decision: the MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)", or an ADR |

"FA" is FerroAstro and "FF" is ferro-fidelity. Crate names drop the `ferroastro-` and `ferro-fidelity-`
prefixes.

## 1. Time

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Two-part Julian dates, calendar ↔ JD (ERFA `cal2jd`, `jd2cal`) | Done | FA `erfa`, `core` (`Epoch<Scale>`) | pyerfa 2.0.1.5 goldens (REF-009) |
| TAI, TT, TCG, TDB, TCB conversions (ERFA `taitt`, `tttcg`, `tttdb`, `tdbtcb` …; Orekit time scales) | Done | FA `time` over `erfa` | pyerfa goldens, f64 and double-double round trips (DEP-010) |
| TDB − TT series (Fairhead & Bretagnon, ERFA `dtdb`) | Done | FA `erfa` | pyerfa goldens; topocentric terms only with u = v = 0 (geocentric) |
| UTC with leap seconds (ERFA `dat`, `utctai`; Orekit leap seconds) | Done | FA `time` (optional hifitime) | IERS and IANA leap-second files, ERFA `dat` (DEP-010) |
| UT1, ΔT, UT1 − UTC from EOP (ERFA `ut1tai`, `ut1utc`; Orekit UT1) | Gap | — | Needs EOP ingestion (section 2) |
| Sidereal time and Earth rotation angle (ERFA `era00`, `gmst06`, `gst06a`) | Partial | FA `erfa` | `era00` and `gmst06` ported (M7 sub-step 1; `t_erfa_c.c` values and pyerfa goldens, f64 and double-double), and `gmst82` for TEME (ADR-0023 C2; `t_erfa_c.c` value only), on raw two-part UT1 and TT dates; `gst06`, `gst06a`, `ee06a` depend on nutation, and the typed `Epoch<Ut1>` API on EOP ingestion |
| GNSS and other system scales (GPS, Galileo, BDT, GLONASS, QZSS, NavIC; Orekit) | Gap | — | GPS and Galileo clocks appear in ROADMAP.md "Later" as proper-time targets, not as time scales |
| CCSDS time codes (Orekit) | Gap (outside the current mission; no decision) | — | Spacecraft telemetry formats |
| Proper time dτ/dt along trajectories | Partial | FA `propagate` (`clocks`), `forces` (`proper_time`) | Three-clock diagnostic PHY-022 implemented as a comparison; the trajectory milestone is "Later" in ROADMAP.md |

## 2. Frames, Earth orientation and precession–nutation

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Type-safe frame tags and rotations | Done | FA `core`, `frames` | `trybuild` compile-fail suite (API-001) |
| ICRF, J2000 ecliptic, ecliptic of date (ERFA `ecm06`, `eqec06`, `eceq06`) | Done | FA `frames` over `erfa` | pyerfa goldens (NUM-014, REF-009) |
| IAU 2006 precession, frame bias (ERFA `p06e`, `pfw06`, `pmat06`, `obl06`, `fw2m`) | Done | FA `erfa` | pyerfa goldens |
| Mercury mean-orbit and solar-equator frames (Park 2017) | Done | FA `frames` | Analytic tests; no oracle has this frame |
| Nutation IAU 1980 / 2000A / 2000B / 2006A (ERFA `nut80`, `nut00a`, `nut00b`, `nut06a`) | Partial | FA `erfa` | `nut00a` and `nut06a` ported (M7 sub-step 2; `t_erfa_c.c` values and the pyerfa `nut06a` golden, f64 and double-double; series tables generated from ERFA's `nut00a.c`); IAU 1980 and 2000B are out of scope (ADR-0018, OI-82). Needed for equinox-based frames (MOD, TOD), whose matrices (`pnm06a` and the rest) come in sub-step 3, and PHY-017 only if it is defined with nutation |
| CIP/CIO: X, Y, s and the celestial-to-intermediate matrix (ERFA `xys06a`, `c2i06a`, `s06`) | Partial | FA `erfa` | `s06`, `eors`, `eo06a` (M7 sub-step 3) and `xy06`, `xys06a`, `c2ixys`, `c2i06a` (M7 sub-step 4; `t_erfa_c.c` values and the pyerfa `xys06a`, `c2i06a` and `c2ixys`-with-dX, dY goldens, f64 and double-double; `xy06` series table generated from ERFA's `xy06.c`), on raw two-part TT dates. The typed GCRS → CIRS API and the terrestrial side (polar motion, `c2t06a`) come in sub-steps 5 and 6; needed for GCRS ↔ ITRS (IERS 2010) |
| Polar motion, TIO locator, terrestrial frames (ERFA `pom00`, `sp00`, `c2t06a`; Orekit ITRF 1988–2020) | Gap | — | Needs EOP |
| EOP ingestion and interpolation (IERS C04, Bulletin A/B; Orekit) | Gap | — | Data handling as in `testdata` (fetch on demand, SHA-256 pins) would fit |
| Equinox-based frames MOD/TOD/GTOD/TEME, Veis (Orekit) | Gap / out of scope | — | TEME only serves SGP4 (non-goal) |
| Geodetic ↔ geocentric, ellipsoids (ERFA `gd2gc`, `gc2gd`; Orekit body shapes) | Gap | — | Small; needed only for Earth observers |
| Local orbital frames (TNW, QSW/RSW; Orekit LOF) | Gap | — | Small; useful for reporting perturbations and covariances |
| Planetary body-fixed frames (IAU WGCCRE rotation models; Orekit) | Partial | FA `frames` (`SunEquatorIau`) | Solar pole only |
| Frame transforms with rates (kinematic composition; Orekit) | Gap | — | Current rotations are constant or rate-free per call |

## 3. Bodies and ephemerides

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| DAF container, SPK type 2 and 3 (Chebyshev) reader, segment chaining | Done | FA `ephem` | jplephem 2.24 (REF-004), `testpo.440` (REF-001); generic over `Real` (DEP-011) |
| DE header constants (`header.4xx`), GMs, asteroid masses | Done | FA `constants`, `system` | SHA-256 pin of `header.440` (PHY-002, REF-002); OI-24 open (#35) for 66 asteroid masses without NAIF ids |
| Asteroid initial states (`sb441-n373`) | Done | FA `system` (`small_bodies`) | REF-003 |
| Other SPK types (1, 21 difference lines; 5; 8, 9, 12, 13 Lagrange/Hermite; 14; 20; NAIF SPK Required Reading) | Gap | — | Needed for spacecraft and small-body kernels from Horizons (types 1/21, 13) |
| SPK writer | Gap | — | Needed if FerroAstro is to publish its own DE440 reproduction as a kernel (M5) |
| Lunar libration angles and Euler-angle segments from DE files; binary PCK | Gap | — | Needed for the DE440 lunar orientation in M5 |
| Text kernels (LSK, PCK, FK) | Gap | — | Leap seconds come from IERS/IANA files instead |
| JPL DE ASCII/binary readers (Orekit `JPLEphemeridesLoader`, IMCCE INPOP) | Partial | FA `ephem` | SPK route only; INPOP is distributed as SPK too, untested |
| Analytic planetary/lunar ephemerides (ERFA `epv00`, `plan94`, `moon98`) | Gap | — | Low priority: DE files are the ground truth (REF-001) |
| Adopting `anise` instead of building | Planned (decision) | FA | OI-72, decision at M5 |
| Horizons cross-check | Partial | FA `testdata` (`horizons`), `precession` | Horizons fetcher and parser done (3 tests citing PHY-016; `precession/tests/data_park2017_horizons.rs`, PHY-015/016); the EIH-FULL ≥ 500 yr comparison not yet (M6) |

## 4. Orbit representations and conversions

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Cartesian ↔ Keplerian (elliptic), Kepler's equation | Done | FA `analytic` (`kepler`) | Analytic tests (NUM-015); Kepler solvers stay in FA by FF ADR-0001 |
| Universal-variable Kepler drift (elliptic, hyperbolic, parabolic) | Done | FA `analytic` (`drift`) | Used by WHFast; tests (NUM-004) cover elliptic and hyperbolic orbits; parabolic untested |
| Jacobi, heliocentric and barycentric coordinates; SSB (Newtonian and relativistic) | Done | FA `system`, `symplectic` | NUM-018 |
| Equinoctial, circular and other non-singular elements (Orekit) | Gap | — | Useful for estimators near e ≈ 0 |
| Mean ↔ osculating element theories (Brouwer, Eckstein–Hechler; Orekit) | Out of scope | — | MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)": Earth-satellite theories |
| Jacobians between element sets (Orekit) | Gap | — | Needed by covariance and OD |

## 5. Propagation and integrators

Orekit's integrators come from Hipparchus. The Fortran equivalents are ODEPACK and the
Mercury6/Swiftest integrators; the C equivalent is REBOUND.

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| IAS15-class adaptive Gauss–Radau 15th order (REBOUND IAS15) | Done | FA `integrators` | REBOUND oracle (REF-005), Brouwer-law diagnostics (NUM-023); NUM-001's ≥ 10⁹-step clause deferred to M5 (#34); #74 open (step collapse near pericentre at tight ε) |
| Fixed-step Adams–Bashforth–Moulton PECE/PECEC, order 8–14 (DE-style; Hipparchus Adams has variable step) | Done | FA `abm` | NUM-002; checkpoints bitwise (CI-010) |
| Gauss–Legendre implicit RK, order 16 | Partial | FA `integrators` (`Irk16`) | NUM-003 `implemented`; compensation-gain shortfall OI-80 |
| Wisdom–Holman / WHFast with correctors 3–11 (REBOUND WHFast) | Done | FA `symplectic` | NUM-004; corrector coefficients checked against the literature in #43 (open) |
| Saha–Tremaine 1PN extension of WH | Planned | FA | NUM-005 (no tests yet) |
| Higher-order symplectic (SABA, WHCK, kernel methods; REBOUND) | Gap | — | Swiftest/REBOUND oracles exist for comparison |
| Hybrid close-encounter integrators (MERCURIUS, TRACE; Swiftest SyMBA, Mercury6 hybrid) | Gap | — | Not needed by the ladder; needed for small-body work |
| Taylor-series / jet integrator (Orekit field propagators use Taylor algebra) | Planned (stretch) | FA (package E) | NUM-025; kept out of FF by ADR-0001 |
| Explicit embedded RK: Dormand–Prince 5(4), 8(5,3), Higham–Hall (Hipparchus) | Gap | — | Starting point: the DOP853 tableau in `ferroastro-abm/src/dp8.rs` (crate-private, fixed-step, no error estimate; the NUM-002 start-up). General-purpose ODE layer; FA or a new FF L2 crate, which needs an ADR (FF ADR-0001 keeps integrators of astrodynamic models out, not ODE solvers as such: to be ruled) |
| Gragg–Bulirsch–Stoer extrapolation (Hipparchus; REBOUND BS) | Gap | — | Same |
| Variable-step variable-order Adams, Nordsieck form (Hipparchus; ODEPACK LSODE non-stiff) | Gap | — | Same |
| Stiff solvers: BDF (LSODE), auto stiff/non-stiff switching (LSODA), sparse/Krylov (LSODES, LSODPK) | Gap | — | Low need for orbital dynamics; needed for thermal, attitude or chemistry models |
| Root finding on the state during integration (LSODAR, Hipparchus events) | Partial | FA `integrators`, `abm`, `symplectic` | Dense output and perihelion event location (NUM-010); no general switching-function API |
| Implicit/DAE systems (LSODI, LSOIBT, LSODIS) | Gap | — | Not needed by the mission |
| Dense output / continuous output | Done | FA (all integrators) | NUM-010 |
| Checkpoint/resume with bitwise continuation | Done | FA `propagate` | CI-010 (REBOUND Simulationarchive is the analogue) |
| Mixed double-double "ephemeris mode" (state, sums and coefficients in double-double, forces in f64; Subbotin scheme) | Done | FA `abm`, `forces`, `propagate` | NUM-007 (M5 key requirement, `draft`) |
| Differential-run harness: toggled bodies or force terms from identical initial conditions | Done | FA `diffrun` | NUM-013, CI-009; no direct analogue in Orekit or REBOUND |
| Benchmark suite against Subbotin et al. 2023 (40-yr EIH run, f64 and mixed double-double) | Partial | FA `bench` | NUM-024 (3 tests); the published, hardware-normalised wall-time comparison is an M5 exit item |
| Variational equations, state-transition matrix (REBOUND variational, Orekit Jacobians) | Planned (stretch) | FA (package E) | NUM-025 (Taylor integrator with variational equations, Later); prerequisite for OD, covariance and fitting |
| Unified propagator interface, step handlers, ephemeris generation (Orekit) | Partial | FA `propagate`, `scenario` | Scenario-driven runner with output cadence; not a general API |
| Analytic propagators: Kepler (Orekit `KeplerianPropagator`) | Done | FA `analytic` | — |
| SGP4/SDP4, TLE, GNSS broadcast, Brouwer–Lyddane, Eckstein–Hechler, DSST (Orekit) | Out of scope | — | MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)" |
| CR3BP and Lagrange-point trajectories (Orekit) | Gap | — | Not in the mission |
| Run-level parallelism, SIMD force kernels (REBOUND WHFast512) | Partial | FA `forces` (`soa`), `propagate` | NUM-021 (bitwise SIMD), NUM-022 (batch runs) |

## 6. Force models

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Newtonian point masses, tiered N-body | Done | FA `forces` (`nbody`, `soa`) | REBOUND, Swiftest, Mercury6 oracles (REF-005, 007, 008); PHY-012/013 |
| EIH 1PN N-body with PPN β, γ (REBOUNDx `gr_full`; Orekit `Relativity` single-body) | Done | FA `eih` | REBOUNDx `gr_full` (REF-005); second transcription check NUM-020 |
| Schwarzschild PPN, SR-Kepler, 1PN test-particle Lagrangian (REBOUNDx `gr`, `gr_potential`) | Done | FA `forces` (`central`, `relativity`) | Analytic oracles PHY-004…009; Orekit single-body (REF-006) |
| Lense–Thirring (REBOUNDx `lense_thirring`; Orekit) | Done | FA `forces` | PHY-011, NUM-019 |
| Central-body J₂ with reaction (REBOUNDx `gravitational_harmonics` J2/J4; Orekit `J2OnlyPerturbation`) | Done | FA `forces` (`oblateness`, `nbody`) | PHY-010, NUM-019; Orekit oracle |
| Geocentric Moon with Taylor-expanded third-body tidal term | Done | FA `forces`, `system` (`earth_moon`) | NUM-008 |
| Time-varying solar GM (REBOUNDx `modify_mass`) | Done | FA `forces` (`nbody::gm_rate`) | PHY-023; convention fitted against `de440.bsp` (OI-04, M5) |
| Comparison models: conformal gravity, Proper Time (Gill) | Done | FA `forces` (`conformal`, `proper_time`) | PHY-020/021, never in the ladder (ADR-0016); #59 |
| Spherical-harmonic gravity field of degree and order n (ICGEM, EGM, SHA, GRGS formats; Orekit) | Gap | — | Needs normalised associated Legendre functions (FF L1, not on the FF roadmap) |
| Zonal harmonics beyond J₂ (REBOUNDx J4; DE440 Earth J2–J5, lunar field) | Gap | — | Needed for DE440-class lunar and Earth physics in M5 |
| Earth and lunar body tides, lunar libration torques, figure–figure (DE440 §3) | Gap | — | M5 scope ("DE440 reproduction") needs it for the Moon; not yet in a requirement. #42 tracks the open Mercury residuals against `de440.bsp` |
| Solid and ocean tides on satellites, pole tide (Orekit) | Out of scope | — | MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)" |
| Atmospheric drag and density models (DTM2000, JB2008, NRLMSISE-00, Harris–Priester; Orekit) | Out of scope | — | MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)" |
| Solar radiation pressure with eclipses, albedo/IR (Orekit; REBOUNDx radiation forces, Yarkovsky) | Gap | — | Out of scope for satellites; Yarkovsky matters for asteroid work, not for the ladder |
| Empirical and stochastic accelerations, manoeuvres (Orekit; REBOUNDx `stochastic_forces`) | Gap (outside the current mission; no decision) | — | Spacecraft modelling |
| Migration, gas drag, planetary tides (REBOUNDx) | Gap (outside the current mission; no decision) | — | Planet-formation physics |

## 7. Events, estimation, measurements and covariance

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Event detectors: apsides | Done | FA `integrators`, `abm`, `symplectic` | Perihelion passages (NUM-010) |
| Other detectors: nodes, eclipses, elevation, dates, boolean combinations (Orekit) | Gap | — | Node crossings would be useful for the ladder diagnostics |
| Precession estimators (Park 2017, passages, LRL, spectral) | Done | FA `precession` | NUM-011/012; stays in FA by FF ADR-0001 |
| Linear weighted least squares with covariance, rank and condition (Hipparchus, LAPACK `gels`-class) | Done | FF `lsq` (steps 7.3–7.5) | NIST StRD certified values, mpmath goldens (FF NUM-021…024; FF NUM-025, the Jacobi solver, is still Planned) |
| Nonlinear least squares: Levenberg–Marquardt, Gauss–Newton (MINPACK `lmder`, `lmdif`, `lmstr`; Hipparchus; Orekit batch LS) | Gap | — | Needed for OD and for any ephemeris fit ("Later"); natural FF L2 package over `lsq` |
| Nonlinear systems (MINPACK `hybrd`, `hybrj`) and derivative checking (`chkder`) | Gap | — | Same package |
| Kalman filters (EKF, UKF, semi-analytical; RTS smoother; Orekit) | Gap (outside the current mission; no decision) | — | Spacecraft OD; an ephemeris fit (Later) would use batch least squares |
| Measurement models (range, range-rate, angles, GNSS, TDOA; Orekit) | Out of scope / gap | — | Ground-station and GNSS measurements of satellites: MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)". Only optical astrometry and planetary radar would matter for an ephemeris fit (Later) |
| Covariance propagation by STM, frame and element transforms (Orekit) | Gap | — | Needs variational equations (section 5) |
| Initial orbit determination (Gauss, Laplace, Gibbs, Lambert; Orekit) | Gap | — | Lambert is generally useful; others are OD |
| Collision probability, CCSDS CDM (Orekit) | Gap (outside the current mission; no decision) | — | Conjunction assessment, mostly for Earth satellites |

## 8. Astrometry and observers (SOFA/ERFA)

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Astrometry: aberration, light deflection, apparent places, ICRS ↔ CIRS ↔ observed (ERFA `atci13`, `atco13`, `aper`, `ld`, `ab`) | Gap | — | Needs nutation and EOP (section 2) |
| Refraction (ERFA `refco`; Orekit troposphere models) | Gap | — | Observer-side |
| Star catalogue conversions (FK4/FK5/Hipparcos, proper motion `pmsafe`, `starpm`) | Gap | — | Outside the current mission |
| Galactic and horizon coordinates (ERFA `icrs2g`, `hd2ae`) | Gap | — | Small |
| Fundamental arguments (ERFA `fal03` …) | Done | FA `erfa` | The fourteen IERS 2003 `fa*03` routines (M7 sub-step 2; `t_erfa_c.c` values, f64 and double-double); no golden column of their own, so `falp03`, `fad03` and `fane03` were checked only by `t_erfa_c.c` until `s06` (sub-step 3) used `falp03` and `fad03`; `fane03`, used only by `xy06` (sub-step 4), still has no multi-epoch check (no `xy06` golden column) |
| Vector/matrix and angle utilities (ERFA `rx`, `rxp`, `anp`, `s2c`, `c2s` …) | Partial | FA `erfa` (`vecmat`) | Subset needed by the ported routines |

## 9. Numerics foundation (ferro-fidelity)

Fortran/C reference: SLATEC/FDLIBM-class special functions, QUADPACK, MINPACK, LAPACK, FFTPACK/FFTW, RNG
libraries. Java reference: Hipparchus.

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Scalar backends f64, double-double, f128; error-free transformations, compensated sums | Done | FF `real` (FA `real` is a shim until M3 exits, ADR-0017) | Arbitrary-precision oracle (FF NUM-002, derived from FA DEP-012), reproducibility digests on x86-64 and aarch64 |
| Elementary functions with stated bounds (f64 via `libm`, double-double) | Done | FF `real` | mpmath golden tables; 4.1b (libm vs platform benchmark) decision pending; FF #28 (no large-argument reduction in double-double sin/cos) |
| Fixed-point types | Planned | FF `fixed` | FF ROADMAP step 2, ADR-0007 |
| Elliptic integrals (Carlson, Legendre), erf/erfc/Φ/Φ⁻¹, Γ and ln Γ | Done | FF `special` | mpmath goldens, digest sets |
| Bessel, hypergeometric, zeta, incomplete Γ/β, complex arguments | Planned (later ADRs) | FF | FF ROADMAP, "Later ADRs" |
| Associated Legendre functions (for gravity fields) | Gap | — | Not named in the FF roadmap |
| Chebyshev series fit and evaluation | Partial | FA `ephem` (`cheb`, Clenshaw evaluation) | No fitting; an SPK writer would need it |
| Root finding: bisection, Brent, TOMS 748, safeguarded Newton (MINPACK has none; Hipparchus solvers) | Done | FF `roots` | APS 1995 suite, published counts |
| Quadrature: Gauss–Legendre; QUADPACK QAG/QAGI-class adaptive Gauss–Kronrod (QK15–61 class rules, no QAGS extrapolation); plus tanh–sinh (not QUADPACK) | Done | FF `quad` | mpmath tables, digests |
| QUADPACK ε-algorithm extrapolation (QAGS, QAGP), oscillatory/Fourier/Cauchy weights (QAWO, QAWF, QAWC, QAWS) | Gap | — | Tanh–sinh handles many endpoint singularities that QAGS treats by extrapolation; Clenshaw–Curtis deferred by FF ADR-0010 |
| Dense linear algebra: Cholesky, Householder QR with pivoting | Done | FF `lsq` | — |
| Symmetric eigen-solver (Jacobi, n ≤ 64) | Planned | FF `lsq` | FF ROADMAP 7.6; digest set 7.7 |
| LU, SVD, non-symmetric eigenproblems, matrix exponential (LAPACK; Hipparchus) | Gap | — | SVD is the fallback for rank-deficient OD; nothing requests it yet |
| FFT with a reproducibility contract (FFTPACK; Hipparchus) | Planned | FF `fft` (from FA `precession::spectral` radix-2) | FF ROADMAP step 8 |
| Counter-based RNG (Philox/Threefry) | Planned | FF `rng` | FF ROADMAP step 9 |
| Interpolation (Lagrange, Hermite, splines; Hipparchus) | Gap | — | Needed for SPK types 8/9/12/13 and EOP |
| Automatic differentiation / Taylor algebra (Hipparchus `DerivativeStructure`) | Planned (stretch) | FA (package E) | NUM-025 |
| Statistics, probability distributions, clustering (Hipparchus) | Gap | — | Only Φ and Φ⁻¹ exist |
| High-precision oracle and vector harness crates | Planned | FF `oracle`, `vectors` | FF ROADMAP step 3 (tests use astro-float/mpmath meanwhile) |

## 10. File formats and data handling

| Capability (reference) | Status | Owner | Verification / remark |
|---|---|---|---|
| Fetch-on-demand data with SHA-256 pins and provenance sidecars | Done | FA `testdata` | DEP-017 (no JPL data bundled) |
| Scenario spec (TOML) shared with every oracle | Done | FA `scenario` | CI-002, JSON Schema |
| CCSDS OEM/OPM/OMM/OCM, AEM/APM, TDM, CDM (Orekit) | Gap (outside the current mission; no decision) | — | OEM would be a cheap interchange format; the rest serves spacecraft operations |
| SP3, RINEX, SINEX, ANTEX, CRD/CPF (Orekit) | Out of scope | — | MISSION non-goal "Earth-satellite operations (SGP4, TLE handling, ground stations)": GNSS and SLR satellite and ground-station data |
| IERS EOP and leap-second files | Partial | FA `testdata`, `time` | Leap seconds only |

## 11. Attitude and manoeuvres

Orekit attitude laws (nadir, target and inertial pointing, GNSS yaw-steering, tabulated, torque-free),
impulsive and continuous manoeuvres, and indirect optimal control: **Gap (outside the current mission;
no decision)**. The MISSION non-goal names only Earth-satellite operations, so it does not exclude
these. The only orientation the mission needs is that of bodies (solar pole now,
lunar libration in M5; see sections 3 and 6).

## Suggested order (suggestion only)

These suggestions follow the milestones in ROADMAP.md. They do not change them; the maintainer decides.

1. **Inside M5 (DE440 reproduction):** lunar libration and figure torques, Earth and lunar zonal
   harmonics and tides (section 6), reading libration angles from the DE file (section 3), and an
   SPK writer with Chebyshev fitting. These are the gaps that stand between the current N-body and
   "reproduce DE440". None of them has a requirement yet.
2. **Finish what is planned:** FF 7.6/7.7 (symmetric eigen), FF step 8 (FFT, which also retires FA's
   private radix-2), FF step 9 (RNG), NUM-005, and closing OI-80 for NUM-003.
3. **Earth orientation in `ferroastro-erfa`:** nutation 2006/2000A, CIO/CIP, ERA/GMST, polar motion and
   EOP ingestion, verified against pyerfa as the existing ports are (REF-009). This is the largest
   SOFA/ERFA family not yet ported. It also opens the way to Horizons cross-checks from Earth
   observers (PHY-016) and to astrometry (section 8).
4. **A general ODE layer and variational equations:** an embedded RK 8(5,3), Bulirsch–Stoer and a
   variable-order Adams. Then variational equations with an STM, which are the prerequisite for
   covariance, OD and the "Later" observational fit. An ADR should decide where it lives (FA, or an
   FF L2 crate if ADR-0001 is read to allow generic ODE solvers).
5. **Nonlinear least squares (MINPACK class)** in FF over `lsq`, again with NIST StRD nonlinear
   certified values as an oracle. This is needed before any fitting.
6. **Interpolation and further SPK types (13, 9, 1/21)**, for Horizons small-body and spacecraft
   kernels.
7. **Spherical-harmonic gravity (associated Legendre in FF L1)**, only if the mission widens to
   planetary orbiters or satellites.
8. Leave SGP4/TLE, drag, satellite tides, ground-station measurements and GNSS formats out of scope,
   as the MISSION non-goal says. Kalman OD, CCSDS formats, attitude and manoeuvres are not excluded by
   any decision; they could stay unscheduled, or the maintainer could exclude them explicitly.

## Uncertainties

- Orekit's feature list was read from the `index.md` of its public site sources in the GitHub mirror,
  because www.orekit.org refused automated access. The mirror's newest release tag is 14.0, while
  the oracle container pins 13.1.9 (REF-006).
- The list of NAIF SPK types was taken from a summary of the Required Reading page, not from a
  verbatim read of each type's section.
- The REBOUND integrator list comes from its README. The REBOUND user guide refused automated access
  (HTTP 429).
- The ERFA function families are named from ERFA's public README and the SOFA/ERFA function
  naming. No SOFA file was fetched.
- "Done" means code with citing tests on `main`. Most of these requirements are still `draft`
  (TRACE.md: 12 `verified`, 2 `implemented` of 128).
- Whether a generic ODE solver falls under FF ADR-0001's exclusion ("Taylor jets and integrators
  (FerroAstro solvers package E)") is an interpretation for the maintainer.

## Sources

Public documentation, accessed 2026-12-13:

- Orekit features, site source `src/site/markdown/index.md` (Apache-2.0), GitHub mirror:
  <https://github.com/CS-SI/Orekit/blob/develop/src/site/markdown/index.md>; releases:
  <https://github.com/CS-SI/Orekit/releases>. (<https://www.orekit.org/> refused automated access.)
- Hipparchus overview and user guide: <https://hipparchus.org/>, <https://hipparchus.org/user-guide.html>;
  ODE user-guide page (integrator tables):
  <https://github.com/Hipparchus-Math/hipparchus/blob/develop/hipparchus-ode/src/site/markdown/index.md>.
- ERFA README: <https://github.com/liberfa/erfa/blob/master/README.rst>.
- ODEPACK: <https://www.netlib.org/odepack/>, <https://www.netlib.org/odepack/opkd-sum>.
- QUADPACK: <https://www.netlib.org/quadpack/>.
- MINPACK: <https://www.netlib.org/minpack/>.
- NAIF SPK Required Reading: <https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/spk.html>.
- REBOUND README (documentation only): <https://github.com/hannorein/rebound/blob/main/README.md>.
- REBOUNDx effects list: <https://reboundx.readthedocs.io/en/latest/effects.html>.

Repositories (`origin/main`, 2026-12-13): FerroAstro `crates/`, `docs/strategy/ROADMAP.md`,
`docs/requirements/` (TRACE.md, OPEN-ITEMS.md), `docs/adr/`; ferro-fidelity `crates/`,
`docs/governance/ROADMAP.md`, `docs/adr/0001-charter-scope-and-layering.md`; open issues of both.
