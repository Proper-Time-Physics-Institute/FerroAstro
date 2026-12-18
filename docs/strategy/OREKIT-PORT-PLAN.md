<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Orekit port plan (O-lane)

The phased, dependency-ordered plan for the full port of Orekit 14.0 (with the Hipparchus 5.0 parts
it needs) into FerroAstro, proposed by [ADR-0021](../adr/0021-orekit-port.md). The founder decided
on 2026-12-18 that the port is complete, lives in this repository as new `ferroastro-*` crates, and
runs as a lane **next to** the roadmap, outside the Mercury ladder (ADR-0021 D-1 to D-4).

**Status: proposed.** Nothing in this plan starts before the founder signs off ADR-0021 and the open
decisions in [section 6](#6-open-decisions-for-the-founder). No milestone in [ROADMAP.md](ROADMAP.md)
changes, and no ladder milestone waits on this lane. PR counts are rough planning estimates, not
commitments.

## 1. Inventory (2026-12-18)

Sources: Orekit tag `14.0` (commit `884e7fd`, 2026-12-04) and Hipparchus tag `5.0` (commit `3d74532`),
both Apache-2.0. Counts cover `src/main/java` only; "code" means lines that are neither blank nor
comments. Orekit in total: 2 517 files, 476 884 lines, about 193 000 code lines.

| Orekit package | Files | Code lines | Main intra-Orekit dependencies | Main Hipparchus use |
|---|---|---|---|---|
| `time` (incl. clocks) | 93 | 6.6k | errors, utils, data, frames (EOP) | field elements, differentiation, interpolation |
| `frames` (incl. encounter) | 87 | 9.5k | time, utils, errors, data, bodies | 3D geometry, field, solvers |
| `bodies` | 31 | 4.3k | time, frames, utils, data | 3D geometry, solvers |
| `orbits` (incl. CR3BP) | 55 | 9.8k | errors, utils, time, frames, propagation | linear algebra, differentiation |
| `propagation` root | 28 | 2.7k | orbits, time, utils, frames, attitudes, forces, estimation, control | ODE, events, linear algebra |
| ↳ `analytical` (Kepler, Eckstein–Hechler, Brouwer–Lyddane, TLE, GNSS, Intelsat) | 131 | 14.8k | | |
| ↳ `semianalytical` (DSST) | 71 | 13.0k | | |
| ↳ `numerical` / `integration` | 21 / 11 | 2.6k / 1.9k | | |
| ↳ `events` | 154 | 8.5k | | |
| ↳ `conversion` / `covariance` / `relative` / `sampling` | 80 / 9 / 32 / 16 | 3.5k / 1.2k / 1.6k / 0.5k | | |
| `forces` (gravity, drag, radiation, maneuvers, empirical, inertia) | 127 | 9.9k | propagation, time, utils, frames | 3D geometry, field |
| `attitudes` | 47 | 3.6k | utils, time, frames, propagation | 3D geometry, ODE, elliptic functions |
| `estimation` (measurements, Kalman, least squares, IOD) | 270 | 16.7k | utils, propagation, time, signal, frames, gnss, orbits | linear algebra, filtering, optim |
| `files` (CCSDS 24.6k; RINEX, SINEX, SP3, ILRS, IIRV, SPICE, STK, general) | 582 | 45.3k | utils, time, errors, propagation, frames, gnss, data | 3D geometry, linear algebra |
| `gnss` (metric messages, antenna, attitude, rflink) | 196 | 10.5k | utils, time, errors, frames, propagation | solvers |
| `models/earth` (atmosphere 6.3k, ionosphere, troposphere, weather, tides, tessellation, geoid, geomagnetic) | 159 | 19.0k | time, utils, bodies, data, frames | interpolation, spherical geometry |
| `ssa` (collision, metrics) | 18 | 1.9k | frames, orbits, files | linear algebra, quadrature |
| `control` (indirect, Lambert heuristics, relative) | 107 | 5.3k | propagation, utils, frames, orbits | 3D geometry, linear algebra |
| `utils` (incl. parameter drivers, units) | 113 | 12.1k | time, errors, frames, propagation, orbits | differentiation, linear algebra |
| `data` (DataContext, loaders, filters) | 40 | 3.3k | errors, time, frames, models, forces | — |
| `errors`, `geometry` (FoV), `signal`, annotations, compiler | 39 | 2.1k | | |

**Cycle edges** that point backwards in the planned order and must be moved down or inverted
through a trait (ADR-0021 §6), checked against the imports at the 14.0 tag: `time` → `frames`
(`EOPHistory`, `LazyLoadedEop`); `time` → `gnss` (`SatelliteSystem`, used by `GNSSDate`); `frames` →
`models` (`ReferenceEllipsoid`, `GeoMagneticField`); `frames` → `files` (CCSDS frame definitions);
`utils` → `propagation`, `orbits`, `frames`, `attitudes`; `orbits` → `propagation` (plane-crossing
events); `propagation` → `estimation` and `control`; `data` → `models`, `forces`, `files` (lazy
loaders, Hatanaka filter); `models/earth` → `forces` (`Geoid` uses the gravity potential) and →
`gnss.metric` (`SsrVtecIonosphericModel`); `files.ccsds` → `ssa` (`PocMethodType`).

**Moved down** to break them: the `gnss` identifier types, which import only `time`, `errors` and
`utils` (`SatelliteSystem`, `SatInSystem`, `ObservationType`, `PredefinedObservationType`,
`MeasurementType`, `GnssSignal`, `PredefinedGnssSignal`, `SignalCode`, `RadioWave`, `TimeSystem`,
`PredefinedTimeSystem`, `ObservationTimeScale`), go to O2; `gnss.attitude` and `gnss.antenna`
(ANTEX), which estimation imports, go to O10; the collision-method identifiers CCSDS needs go with
CCSDS in O11.

**Hipparchus reachable from Orekit:** about 60 000–70 000 code lines. Heaviest uses: `FastMath`
(492 imports, **not ported**; ADR-0021 §7), `CalculusFieldElement` (708) and `Field` (259),
`Vector3D` (387) and `FieldVector3D` (276), `Rotation` and `FieldRotation` (144), `RealMatrix` and
decompositions, `Gradient` and the univariate derivatives, the ODE framework with every
Runge–Kutta, GBS and Adams–Nordsieck variant and their field forms, least squares (LM, Gauss–Newton,
sequential), Kalman filters (EKF, UKF, smoother), interpolation, solvers and Jacobi elliptic
functions. `fft`, `clustering`, `dfp` and most of `stat` are not needed.

**Java-to-Rust hazards measured:** 265 `Field*` twin classes (26.3k code lines) that collapse into
`Real`-generic items; 1 117 `throw new OrekitException` sites with 373 message keys; 366
`DataContext.getDefault()` calls; 142 `synchronized` sites; 204 abstract classes and 247
interfaces; 76 event detectors; 93 builders; 163 enums. The mapping rules are ADR-0021 §10.

## 2. What FerroAstro and ferro-fidelity already cover

From [COVERAGE-MAP.md](COVERAGE-MAP.md) (snapshot of 2026-12-13). Where a capability exists with
independent evidence, the port **wraps** it (ADR-0021 §6), and the parity contract records the
FerroAstro-against-Orekit tolerance.

| Area | State | Reused crate |
|---|---|---|
| TAI/TT/TDB/TCB/TCG/UTC, two-part dates | Done | `ferroastro-time`, `ferroastro-erfa`, `ferroastro-core` |
| UT1, ERA, GMST, nutation, CIO/CIP, polar motion, EOP, ITRS chain | Planned in M7 (ADR-0018) | `ferroastro-erfa` (M7) |
| ICRF, IAU 2006 precession, ecliptic frames | Done | `ferroastro-frames` |
| JPL SPK types 2 and 3, DE header constants | Done | `ferroastro-ephem`, `ferroastro-constants`, `ferroastro-system` |
| Cartesian ↔ Keplerian, Kepler equation, universal variables | Done | `ferroastro-analytic` |
| Point mass, J₂, third body, relativity, Lense–Thirring | Done | `ferroastro-forces`, `ferroastro-eih` |
| STM and variational equations | Planned M5 (NUM-026…029, ADR-0020) | ferro-fidelity `ode`, `dual` |
| Roots, quadrature, weighted LSQ (QR, Cholesky), special functions | Done | ferro-fidelity `roots`, `quad`, `lsq`, `special` |
| ODE (DOPRI5/DOP853), dual numbers | Planned (ferro-fidelity steps 10, 11) | ferro-fidelity `ode`, `dual` |

Everything else in section 1 is a gap today. About 45% of Orekit's code is Earth-satellite
operations (SGP4/TLE, drag, GNSS, ground measurements, Earth models, geodesy formats), which
[MISSION.md](MISSION.md) now places in this lane rather than in the ladder.

## 3. Proposed crates

Names avoid "orekit" and "hipparchus" (Apache-2.0 section 6; ADR-0021 §6). Granularity is open
decision Q7. Each crate is placed in `tools/check_layers.py` by its first PR.

| Crate (proposed) | Phase | Content |
|---|---|---|
| `ferroastro-datactx` | O2 | Explicit data context, data providers, loader trait and filters, leap-second file loaders; later phases register their own loaders (space weather, gravity) |
| `ferroastro-dates` | O2, O3 | `TimeOffset`, absolute dates, every Orekit time scale (UT1 and GMST in O3), clocks, date components, the moved-down GNSS identifier types; wraps `ferroastro-time` |
| `ferroastro-frametree` | O3 | EOP history and loaders, run-time frame tree (if Q1 agrees), IERS conventions, ITRF versions, GCRF/CIRF/TIRF/ITRF, MOD/TOD/GTOD/TEME/Veis, topocentric, LOF, transforms with rates; wraps `ferroastro-erfa` and `ferroastro-frames` |
| `ferroastro-bodies` | O4, O6 | Celestial bodies over `ferroastro-ephem`, ellipsoids, geodetic points, geomagnetic field, FoV geometry; the geoid in O6 |
| `ferroastro-orbits` | O5 | Every orbit type and its Jacobians, spacecraft state, additional states |
| `ferroastro-attitudes` | O5 | Attitude providers and laws |
| `ferroastro-events` | O5 | Event-detector trait and catalogue, handlers, boolean and filtered detectors |
| `ferroastro-propagation` | O5, O6 | Propagator trait and core, step handlers, sampling, ephemeris, Kepler, integrated and numerical propagators, STM and Jacobians |
| `ferroastro-forcemodels` | O6, O7 | Spherical-harmonic gravity and its file readers, tides, drag, SRP, maneuvers, empirical forces, for the port lane (the ladder's `ferroastro-forces` is unchanged) |
| `ferroastro-atmosphere` | O7 | DTM2000, JB2006/JB2008, NRLMSISE-00, Harris–Priester, exponential |
| `ferroastro-analytical` | O8 | Eckstein–Hechler, Brouwer–Lyddane, TLE/SGP4/SDP4, GNSS broadcast, Intelsat, conversion, covariance, relative motion, CR3BP |
| `ferroastro-dsst` | O9 | Semi-analytical satellite theory |
| `ferroastro-earthmodels` | O10 | Troposphere, ionosphere (SSR VTEC in O12), weather, displacement, tessellation |
| `ferroastro-estimation` | O10 | Measurements and modifiers, signal, GNSS attitude and antenna (ANTEX), batch least squares, Kalman, IOD |
| `ferroastro-ccsds` | O11 | CCSDS NDM (OEM, OPM, OMM, OCM, AEM, APM, TDM, CDM), KVN and XML |
| `ferroastro-geofiles` | O11 | SP3, RINEX, SINEX and Orbex, ILRS CRD/CPF, IIRV, STK, SPICE kernels as Orekit reads them |
| `ferroastro-gnss` | O12 | GNSS metric messages (RTCM, IGS SSR, NTRIP), rflink, DOP, SEM and YUMA almanacs, IGS utilities |
| `ferroastro-ssa` | O13 | Collision probability, CDM metrics, encounter frames |
| `ferroastro-control` | O13 | Indirect optimal control, Lambert heuristics, relative control |

## 4. Phases

Every crate follows ADR-0021 §4: an inventory-and-seam PR (docs), then `PARITY-CONTRACT.md` and the
pre-registered tolerance vectors, then the recorded corpus from the oracle, then leaf-first port
PRs, each ending green. Oracle families are the Java runner's output groups in the port oracle
image (proposed `ci/oracles/orekit14`, ADR-0021 §5).

### O0 Governance and oracle

* **Scope:** sign-off of ADR-0021; requirement family for the lane (Q8, statuses `draft`); the port
  oracle image (base image by digest, Orekit 14.0 and Hipparchus 5.0 jars by SHA-256, JDK by exact
  version, data by pinned commit and tree digest); the Java corpus runner skeleton (documented API
  only, files in and out, provenance header in every output); an `oracle: orekit14` entry in the
  manual `oracles` workflow with the byte-identical `check` job; the attribution-test template; the
  data-family pins of ADR-0021 §9 that the first phases need (leap seconds, EOP).
* **Crates:** none.
* **Oracle families:** a smoke family (one date, one frame transform) to prove the pipeline.
* **Exit:** the image builds reproducibly twice with the same digests of outputs; the smoke
  corpus regenerates byte-identically; ADR-0021 accepted.
* **Rough size:** 5–8 PRs. **Prerequisite:** founder sign-off.

### O1 Generic numerics in ferro-fidelity

* **Scope:** routed by ADR-0021 §7, decided and built in ferro-fidelity under its own ADRs and
  roadmap: 3D vectors and rotations (if Q2 places them there), interpolation (Hermite, bilinear,
  splines) and polynomials, LU, SVD and eigen, the further ODE methods (classical RK, Higham–Hall,
  GBS, Adams–Nordsieck) with events and dense output beyond ferro-fidelity ADR-0012's first scope,
  nonlinear least squares, Kalman filters, Jacobi elliptic functions, correlated random vectors,
  and second-order AD if Q3 places it there.
* **Crates:** ferro-fidelity's, not FerroAstro's.
* **Oracle families:** ferro-fidelity's evidence; the O-lane re-checks only through its own corpora.
* **Exit:** each piece is released at a ferro-fidelity commit FerroAstro pins (ADR-0017), before the
  O-phase that needs it.
* **Rough size:** about 15 ferro-fidelity steps, 40–60 PRs there. Runs alongside O2–O5; each later
  phase names the pieces it waits for.

### O2 Data-context core and time

* **Scope:** the explicit data context's core (data providers, the loader trait, gzip and the other
  generic filters; the model, force and file loaders are not here, each later crate registers its
  own, which inverts the `data` cycle edges); the leap-second file loaders (pinned in O0);
  `TimeOffset` (exact integer seconds and attoseconds), absolute dates, date and time components,
  the time scales that need no EOP (TAI, TT, TDB, TCB, TCG, UTC, GPS, Galileo, BeiDou, GLONASS, QZSS,
  NavIC), clocks, time-stamped and shiftable interfaces, time interpolation; the moved-down GNSS
  identifier types (section 1).
* **Crates:** `ferroastro-datactx` (core), `ferroastro-dates` (wraps `ferroastro-time`).
* **Oracle families:** `data-loading` (pinned files through the providers and filters),
  `time-scales` (offsets across every leap second, for every scale pair above), `time-components`
  (parsing and formatting, calendar edges), `time-offset` (exact arithmetic at integer boundaries),
  `gnss-ids` (enum parsing and codes, exact).
* **Exit:** all families pass; integer outputs exact; agreement with `ferroastro-time`'s pyerfa
  evidence recorded.
* **Rough size:** 14–20 PRs. **Prerequisites:** O0 (leap-second pins); ferro-fidelity interpolation.

### O3 EOP and frames

* **Scope:** EOP loaders, history and interpolation; the UT1 and GMST time scales, which need EOP;
  IERS conventions 1996/2003/2010 (with their jar tables, ADR-0021 §9), ITRF versions, the
  GCRF/CIRF/TIRF/ITRF chain, equinox-based frames (MOD, TOD, GTOD, TEME, Veis), topocentric and
  local orbital frames, transforms with rates and their interpolation, the run-time frame tree (Q1).
  Hatanaka and the other format-specific filters come in O11.
* **Crates:** `ferroastro-frametree`, `ferroastro-dates` (UT1, GMST).
* **Oracle families:** `eop` (pinned IERS files), `time-scales-eop` (UT1, GMST), `frames-iers`
  (each convention, dated grid), `frames-equinox`, `frames-lof`, `transforms-rates`.
* **Exit:** families pass; the CIO chain agrees with M7's pyerfa evidence within the registered band.
* **Rough size:** 20–28 PRs. **Prerequisites:** O2; O0's EOP pins; M7 (ADR-0018) for the ERFA
  Earth-orientation chain; Q1; terms of the IERS-conventions jar tables (Q10).

### O4 Bodies and Earth shape

* **Scope:** celestial bodies over `ferroastro-ephem`, one-axis ellipsoid, geodetic points,
  reference ellipsoid, geomagnetic models, field-of-view geometry. The geoid imports the gravity
  potential and is ported in O6.
* **Crates:** `ferroastro-bodies`.
* **Oracle families:** `bodies-ephem` (DE440 positions through Orekit's loader), `geodesy`,
  `geomagnetic`, `fov`.
* **Exit:** families pass; body positions also agree with `ferroastro-ephem`'s jplephem evidence.
* **Rough size:** 10–14 PRs. **Prerequisites:** O3; ferro-fidelity spherical geometry for FoV.

### O5 Orbits, state and the propagator core

* **Scope:** Cartesian, Keplerian, circular and equinoctial orbits and their Jacobians; spacecraft
  state and additional states; basic attitude laws; the propagator trait, step handlers and
  sampling; the event framework and detector catalogue; Kepler propagator; bounded ephemerides.
* **Crates:** `ferroastro-orbits`, `ferroastro-attitudes`, `ferroastro-events`,
  `ferroastro-propagation` (core).
* **Oracle families:** `orbit-conversions` (all pairs, near-circular and near-equatorial edges),
  `orbit-jacobians`, `attitude-laws`, `events-kepler` (event times and order), `kepler-propagation`.
* **Exit:** families pass; event order and counts exact; Kepler results also agree with
  `ferroastro-analytic`.
* **Rough size:** 30–40 PRs. **Prerequisites:** O4; ferro-fidelity ODE events and roots.

### O6 Numerical propagation and gravity

* **Scope:** integrated propagator, numerical propagator, Newtonian attraction, Holmes–Featherstone
  spherical harmonics and the ICGEM, EGM, SHM and GRGS readers, third-body, relativity and J₂
  terms (wrapping FerroAstro's where they exist), additional equations, STM and Jacobians (shared
  with NUM-026…029 through ferro-fidelity); the geoid (moved from O4).
* **Crates:** `ferroastro-propagation` (numerical), `ferroastro-forcemodels` (gravity),
  `ferroastro-bodies` (geoid).
* **Oracle families:** `numprop-gravity` (fixed scenarios and spans, per integrator), `sh-gravity`
  (pinned ICGEM field), `geoid`, `stm`.
* **Exit:** families pass at their registered bands; STM checked also against ADR-0020's oracles.
* **Rough size:** 20–28 PRs. **Prerequisites:** O5; ferro-fidelity ODE methods; ADR-0020's M5 work.

### O7 Non-gravitational forces and atmospheres

* **Scope:** drag with DTM2000, JB2006/JB2008, NRLMSISE-00, Harris–Priester and exponential models;
  space-weather readers (CSSI, MSAFE, JB2008 indices); SRP with eclipses; impulse and
  constant-thrust maneuvers and triggers; empirical accelerations; solid and ocean tides (FES2004
  only once its terms are confirmed).
* **Crates:** `ferroastro-forcemodels`, `ferroastro-atmosphere`.
* **Oracle families:** `atmosphere-density` (per model, grid of altitude and solar activity),
  `drag-srp`, `maneuvers`, `tides`.
* **Exit:** families pass; models without confirmed data terms are documented as such (Q10).
* **Rough size:** 22–30 PRs. **Prerequisites:** O6; data terms (Q10).

### O8 Analytical theories

* **Scope:** Eckstein–Hechler, Brouwer–Lyddane, TLE parsing and SGP4/SDP4, GNSS broadcast
  propagators, Intelsat, propagator conversion (fitting), covariance, relative motion, CR3BP.
* **Crates:** `ferroastro-analytical`.
* **Oracle families:** `sgp4` (Orekit's TLE cases plus a published verification set if its terms
  allow), `brouwer-eh`, `gnss-broadcast`, `conversion`, `cr3bp`.
* **Exit:** families pass.
* **Rough size:** 25–35 PRs. **Prerequisites:** O6 (Eckstein–Hechler, Brouwer–Lyddane,
  `J2DifferentialEffect` and their field forms import the gravity potential), and through it O5;
  ferro-fidelity least squares.

### O9 DSST

* **Scope:** the semi-analytical satellite theory with its mean-element and short-period terms.
* **Crates:** `ferroastro-dsst`.
* **Oracle families:** `dsst-mean`, `dsst-osculating`.
* **Exit:** families pass at registered bands.
* **Rough size:** 15–22 PRs. **Prerequisites:** O6, O7.

### O10 Estimation and Earth models

* **Scope:** measurements and modifiers, troposphere, ionosphere and weather models (not the SSR
  VTEC model, which imports `gnss.metric` and moves to O12), displacement models, tessellation,
  signal timing, GNSS attitude and antenna models with the ANTEX loader (moved from O12, because
  estimation imports them), batch least squares, Kalman (extended, unscented, semi-analytical), IOD
  (Gauss, Laplace, Gibbs, Lambert).
* **Crates:** `ferroastro-earthmodels`, `ferroastro-estimation`.
* **Oracle families:** `measurements`, `tropo-iono`, `batch-ls` (recorded orbit-determination runs),
  `kalman`, `iod`.
* **Exit:** families pass; estimation results within registered bands and iteration counts exact.
* **Rough size:** 38–50 PRs. **Prerequisites:** O6–O9; O11a (estimation imports RINEX
  `ObservationData` and `ObservationDataSet`); ferro-fidelity nonlinear LS and Kalman; terms of the
  ITU-R P.834 and NeQuick jar tables (Q10).

### O11 File formats

The formats do not all sit at the same level: their imports put them in three groups, each with its
own prerequisites.

* **Scope and groups:**
  * **O11a** (needs only O5-level code): the general ephemeris-file interfaces, SP3, RINEX
    observation and clock, ILRS CRD and CPF, IIRV, STK, SPICE as Orekit reads it, the Hatanaka
    filter.
  * **O11b** (needs O8): CCSDS NDM (OEM, OPM, OMM, OCM, AEM, APM, TDM, CDM) in KVN and XML, since OMM
    imports the TLE propagator; RINEX navigation, which builds the GNSS navigation messages of
    `propagation.analytical.gnss.data`.
  * **O11c** (needs O10): SINEX and Orbex, since SINEX imports the displacement models.
* **Crates:** `ferroastro-ccsds`, `ferroastro-geofiles`.
* **Oracle families:** one per format: parse → re-write round trips and Orekit's parsed values;
  record order exact; error paths per malformed-input case. Orekit test-resource files are used only
  after their terms are checked and annotated in `REUSE.toml`.
* **Exit:** each format passes independently.
* **Rough size:** 40–55 PRs. **Prerequisites:** O11a: O5. O11b: O8 and O11a. O11c: O10. Within a
  group the formats are independent, so O11a can run in parallel with O6–O9 from O5 on, and O11b
  with O9 and O10 from O8 on.

### O12 GNSS

* **Scope:** metric messages (RTCM, IGS SSR), NTRIP client parsing (no live network in tests), the
  SSR VTEC ionosphere model, rflink, DOP, SEM and YUMA almanac parsers, IGS utilities.
* **Crates:** `ferroastro-gnss`.
* **Oracle families:** `gnss-messages` (recorded byte streams), `gnss-attitude`.
* **Exit:** families pass.
* **Rough size:** 12–18 PRs. **Prerequisites:** O8 (almanacs), O10, O11b.

### O13 SSA and control

* **Scope:** collision probability (Alfriend, Alfano, Chan, Foster, Patera, Laas), CDM metrics,
  encounter frames, indirect optimal control, Lambert heuristics, relative control.
* **Crates:** `ferroastro-ssa`, `ferroastro-control`.
* **Oracle families:** `collision-probability`, `control`.
* **Exit:** families pass; then the lane's closing PR records the denominator of every corpus and
  retires the side-by-side jobs (ADR-0021 §1).
* **Rough size:** 12–18 PRs. **Prerequisites:** O8 (covariance, relative motion, conversion),
  O11b (CCSDS CDM), and through them O6.

**Total:** roughly 200–300 FerroAstro PRs plus 40–60 in ferro-fidelity. O0–O6 is about a third of
the Orekit code (roughly 65 000 of 193 000 code lines, from the table in section 1). Re-derived from
the corrected order, it gives a numerical propagator with spherical-harmonic gravity, frames and
dates, without drag, SRP, analytical theories, estimation or file formats, and only once O1 has
delivered the ODE methods and M7 the Earth-orientation chain. O11 is the largest single block; only
its O11a group runs in parallel from O5 on.

## 5. Order and dependencies

| Phase | Waits for (each edge checked against imports at the 14.0 tag) | Can run alongside |
|---|---|---|
| O1 (ferro-fidelity) | O0 | everything; each phase names the pieces it waits for |
| O2 | O0 | O1 |
| O3 | O2, M7 | O1 |
| O4 | O3 | O1 |
| O5 | O4 | O1 |
| O6 | O5 | O11a |
| O7 | O6 | O8, O11a |
| O8 | O6 | O7, O11a |
| O9 | O6, O7 | O8, O11a, O11b |
| O11a | O5 | O6–O10 |
| O11b | O8, O11a | O9, O10 |
| O10 | O6, O7, O8, O9, O11a | O11b |
| O11c | O10 | O12, O13 |
| O12 | O8, O10, O11b | O11c, O13 |
| O13 | O8, O11b | O10, O11c, O12 |

The critical path is O2 → O3 → O4 → O5 → O6 → O7 → O9 → O10 → O12, with M7 as an external gate on
O3.

## 6. Open decisions for the founder

These are the open questions of ADR-0021, with the same numbers:

* **Q1 Frames:** a run-time frame tree in the port lane beside ADR-0001's typed frames
  (recommended), or typed frames only?
* **Q2 3D geometry:** `Vector3D`/`Rotation` in a new ferro-fidelity crate (recommended) or in
  FerroAstro `core`?
* **Q3 Higher-order AD:** second-order duals in ferro-fidelity (an ADR-0001 amendment there) or a
  FerroAstro crate?
* **Q4 Hipparchus in ferro-fidelity:** ported as a derivative work there, or clean-room with
  Hipparchus as an independent oracle?
* **Q5 Oracle image:** a separate `ci/oracles/orekit14` image (recommended), or bump REF-006's
  13.1.9 image for both uses?
* **Q6 API shape:** idiomatic Rust names with a correspondence table (recommended) or Orekit-shaped
  names?
* **Q7 Crate granularity and names:** the 19 crates of section 3, or fewer, larger crates?
* **Q8 Requirements:** one `draft` requirement family for the lane registered in O0, or per-crate
  requirements in the existing families?
* **Q9 Capacity:** which sessions carry the lane, and whether it shares review capacity with M5 and
  M7 or waits for them.
* **Q10 Data terms:** who confirms the terms of the `orekit-data` families (FES2004, JB2008, CSSI,
  MSAFE, ICGEM) and of Orekit's jar resources (ITU-R P.834, NeQuick, IERS-conventions tables,
  DTM2000), and whether a model without
  testable data is ported anyway with synthetic-input characterization only.
