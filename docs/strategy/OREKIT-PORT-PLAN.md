<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Orekit port plan (O-lane)

The phased, dependency-ordered plan for the full port of Orekit 14.0 into FerroAstro, on top of
ferro-fidelity's clean-room numerics (Hipparchus itself is not ported), decided by [ADR-0021](../adr/0021-orekit-port.md). The founder decided
on 2026-12-18 that the port is complete, lives in this repository as new `ferroastro-*` crates, and
runs as a lane **next to** the roadmap, outside the Mercury ladder (ADR-0021 D-1 to D-4).

**Status: accepted** (ADR-0021 accepted by the founder on 2026-12-18, D-9: "Accept it"). On 2026-12-18 the founder also decided Q1, Q4, Q5, Q6, Q7, Q8 and Q10 (ADR-0021
D-5 to D-8; [section 6](#6-decided-questions); recorded in [PR #93 comment 7855840270](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/93#issuecomment-7855840270),
and the data families in [comment 7857432425](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/93#issuecomment-7857432425)): Hipparchus itself is not ported and ferro-fidelity
stays clean-room (the Orekit files based on Hipparchus code are ported as Orekit files, section 1), the API is idiomatic Rust, data terms are approved per family, and the lane starts
with fewer, larger crates, one `ORK-xxx` requirement family and a separate Orekit 14 oracle image.
The same day, by questionnaire answers to the maintainer session, the founder accepted ADR-0021 and
decided the last three questions (D-9 to D-12, [section 6](#6-decided-questions)): 3D geometry goes to
ferro-fidelity, clean-room (Q2); higher-order AD extends ferro-fidelity's dual type (Q3); and the lane
shares capacity at a lower priority (Q9). With the sign-off given, the lane may start with O0. It
waits on two ferro-fidelity requests besides the numerics of O1: generic 3D vectors and rotations, and
higher-order and multivariate duals after ferro-fidelity ROADMAP step 11 (O1). No
milestone in [ROADMAP.md](ROADMAP.md)
changes, and no ladder milestone waits on this lane. PR counts are rough planning estimates, not
commitments.

## 1. Inventory (2026-12-18)

Sources: Orekit tag `14.0` (commit `884e7fd`, 2026-12-04) and Hipparchus tag `5.0` (commit `3d74532`),
both Apache-2.0. Counts cover `src/main/java` only; "code" means lines that are neither blank nor
comments. Orekit in total: 2 517 files, 476 884 lines, about 210 000 code lines (209 912; the command is in
ADR-0021, More Information: block comments removed, then line comments, then non-blank lines
counted; the per-package figures below reproduce under the same rule).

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

With the nine crates of section 3 (the maintainer session's reading of D-8), several of these edges become module cycles inside one crate, which
Rust allows: `time` → `frames` and `frames` → `models` (ellipsoid, geomagnetic field) inside
`ferroastro-refsys`, `orbits` → `propagation` inside `ferroastro-flight`, `models/earth` → `forces`
inside `ferroastro-models`. The rest still cross crates. Section 3 lists every cross-crate edge that
runs against the crate order, derived from the imports, with the move or inversion that removes it.

**Moved down** to break them: the `gnss` identifier types, which import only `time`, `errors` and
`utils` (`SatelliteSystem`, `SatInSystem`, `ObservationType`, `PredefinedObservationType`,
`MeasurementType`, `GnssSignal`, `PredefinedGnssSignal`, `SignalCode`, `RadioWave`, `TimeSystem`,
`PredefinedTimeSystem`, `ObservationTimeScale`), go to O2; the CCSDS `OrbitRelativeFrame`, which
`frames.LOFType` uses, goes to O3 (`frames` imports `ModifiedFrame` only for a Javadoc link); `gnss.attitude` and
`gnss.antenna` (ANTEX), which estimation imports, go to O10; the collision-method identifiers CCSDS
needs go with CCSDS in O11. Section 3 adds the further moves the crate order needs.

**Hipparchus reachable from Orekit:** about 60 000–70 000 code lines. None of it is ported (ADR-0021
D-5; the Hipparchus-based Orekit files below are Orekit files, not Hipparchus code): the generic numerics come from ferro-fidelity, written from papers (phase O1). Heaviest uses: `FastMath`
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

**Licence-grant check** (ADR-0021 §8), run on all 2 517 main files at the 14.0 tag: every file
carries the Apache-2.0 grant. Two files carry terms beyond it (`Laas2015.java`, MIT;
`OceanLoading.java`, the IERS Conventions Software License of HARDISP.F), and eleven are based on
Hipparchus code (six event classes, the two step normalizers, `InsidePointFinder`, one method each of
`EllipsoidTessellator` and `NewcombOperators`). That count covers file-level statements only. In
addition, the `package-info.java` files of `propagation.events` and `propagation.sampling` say at
package level that the low-level interfaces and classes of those packages are heavily based on
Hipparchus classes (from `ode.events`, and for the `OrekitXxx` sampling types the classes with
similar names in `ode`); the port treats that whole low-level layer like the eleven files. Hipparchus itself is never ported;
these Orekit files are ported as Orekit files, from the Orekit copy, under the Orekit attribution,
with the three pertinent notices of Hipparchus's NOTICE carried under Apache-2.0 section 4(d), and
Hipparchus is not an independent check of that logic. The three commands of the check, their output
and the rule for each file are in ADR-0021 §8.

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

## 3. Crates

Names avoid "orekit" and "hipparchus" (Apache-2.0 section 6) and stay clear of existing crate names
(ADR-0021 §6). The lane starts with **nine larger crates** (the maintainer session's reading of ADR-0021 D-8, which
says "fewer, larger crates" and names no number) and splits one later only
where a boundary proves itself. Each crate is placed in `tools/check_layers.py` by its first PR, and
its modules land phase by phase.

| Crate | Phases | Content |
|---|---|---|
| `ferroastro-refsys` | O2, O3, O4 | Explicit data context, data providers, loader trait and generic filters, leap-second loaders; `TimeOffset`, absolute dates, every Orekit time scale (UT1 and GMST in O3), clocks, date components, the moved-down GNSS identifier types; EOP history and loaders, IERS conventions, ITRF versions, GCRF/CIRF/TIRF/ITRF, MOD/TOD/GTOD/TEME/Veis, topocentric and local orbital frames, transforms with rates, the run-time frame tree where frames are dynamic (D-6); celestial bodies over `ferroastro-ephem`, ellipsoids, geodetic points, geomagnetic field, FoV geometry. Wraps `ferroastro-time`, `ferroastro-erfa`, `ferroastro-frames` and `ferroastro-ephem` |
| `ferroastro-flight` | O5, O6 | Every orbit type and its Jacobians, spacecraft state and additional states, attitude providers and laws, the event-detector trait and catalogue, the propagator trait and core, step handlers, sampling, ephemerides, Kepler, integrated and numerical propagators, STM and Jacobians, the force-model trait |
| `ferroastro-models` | O6, O7, O10 | Newtonian and spherical-harmonic gravity with the ICGEM, EGM, SHM and GRGS readers, third-body, relativity and J₂ (wrapping FerroAstro's), the geoid; drag with every atmosphere model and the space-weather readers, SRP, maneuvers, empirical forces, tides; in O10 troposphere, ionosphere (not SSR VTEC), weather, displacement, tessellation. The ladder's `ferroastro-forces` is unchanged |
| `ferroastro-orbittheory` | O8, O9 | Eckstein–Hechler, Brouwer–Lyddane, TLE/SGP4/SDP4, GNSS broadcast, Intelsat, propagator conversion, covariance, relative motion, CR3BP; DSST |
| `ferroastro-formats` | O11a, O11b, O11c | General ephemeris-file interfaces, SP3, RINEX (observation, clock, navigation), ILRS CRD/CPF, IIRV, STK, SPICE as Orekit reads it, the Hatanaka filter; CCSDS NDM (OEM, OPM, OMM, OCM, AEM, APM, TDM, CDM) in KVN and XML with the collision-method identifiers; SINEX and Orbex |
| `ferroastro-estimation` | O10 | Measurements and modifiers, signal timing, GNSS attitude and antenna (ANTEX), batch least squares, Kalman, IOD |
| `ferroastro-gnss` | O12 | GNSS metric messages (RTCM, IGS SSR, NTRIP), the SSR VTEC ionosphere, rflink, DOP, SEM and YUMA almanacs, IGS utilities |
| `ferroastro-ssa` | O13 | Collision probability, CDM metrics, encounter frames |
| `ferroastro-control` | O13 | Indirect optimal control, Lambert heuristics, relative control |

The crate order is `refsys` ← `flight` ← `models` ← `orbittheory` ← `formats` ← `estimation` ←
`gnss`, with `ssa` over `formats` and `orbittheory`, and `control` over `orbittheory`. `formats`
takes its dependencies group by group (O11a needs only `flight`). Orekit's imports do not follow
this order by themselves. Crate dependencies point one way only after the moves and inversions in
the table below; each crate's first PR (ADR-0021 §4, phase 1) carries out those that touch it, and
its PORTING.md records them. The crate contents above are before these moves.

**Edges against the crate order** (derived from the imports at the 14.0 tag, 2026-12-18). Method:
every non-`package-info` file of `src/main/java`, except `annotation` and `compiler`, is assigned to
a crate as this section and section 1 place it (`utils`, which neither places, counts as `refsys`;
in `propagation.analytical` only the Kepler, ephemeris and abstract classes count as `flight`; of
`forces` only `ForceModel`; of `models.earth` the ellipsoid, `EarthShape` and geomagnetic classes
count as `refsys` and the SSR VTEC model as `gnss`). Its references are the `org.orekit` imports whose
simple name it uses in code outside comments, the classes of its own package that it names in code,
and fully qualified `org.orekit` names. An edge from crate A to crate B is listed when B is neither A
nor below A in the order. The result is **103 class-level edges from 52 files, in 11 crate pairs:
69 are removed by moving a class, 34 by inverting the edge through a trait in the lower crate.**
With the moves applied, the same script finds the 34 inverted edges and no others. Eight more
imports run against the order but serve only Javadoc links (for example `GroundAtNightDetector` →
`ITURP834AtmosphericRefraction`, `DataContext` → `KlobucharIonoCoefficientsLoader`,
`OriginTransformProvider` → `ModifiedFrame`, `EventDetectorsProvider` → `DSSTForceModel`); they are
not dependencies, and the Rust docs name those types in prose. The cycles absorbed as module cycles
inside one crate (section 1) do not cross crates and are not listed.

| From → to | Edges (files) | Orekit source → target | Resolution |
|---|---|---|---|
| `refsys` → `flight` | 29 (9) | `utils.StateFunction`, `StateJacobian`, `MultipleShooting`, `MultipleShooter`, `AbstractMultipleShooting`, `ExtendedStateScalarFunction`, `OccultationEngine`, `DerivativeStateUtils`, `Differentiation` → spacecraft states, orbits, attitudes, `NumericalPropagator`, `EpochDerivativesEquations` | **Moved up:** these nine classes go to `ferroastro-flight`, in O5 (`MultipleShooter` and `AbstractMultipleShooting`, which import the numerical propagator, in O6) |
| `refsys` → `flight` | 5 (5) | the `geometry.fov` field-of-view classes → `propagation.events.VisibilityTrigger` | **Moved down:** `VisibilityTrigger`, an enum with no Orekit imports, goes to `ferroastro-refsys` (O4, with FoV) |
| `refsys` → `orbittheory` | 2 (1) | `utils.Fieldifier` → `StateCovariance`, `FieldStateCovariance` | **Moved:** both covariance classes go down to `ferroastro-flight` (O5, next row) and `Fieldifier` goes up to `ferroastro-flight` (O5) |
| `flight` → `orbittheory` | 1 (1) | `propagation.analytical.Ephemeris` → `StateCovariance` | **Moved down:** `StateCovariance` and `FieldStateCovariance`, which import only `errors`, `frames`, `orbits`, `time` and `utils`, go to `ferroastro-flight` (O5) |
| `refsys` → `orbittheory` | 1 (1) | `time.GLONASSDate` → `propagation.analytical.gnss.data.GNSSConstants` | **Moved down:** `GNSSConstants`, with no Orekit imports, goes to `ferroastro-refsys` with the GNSS identifier types (O2) |
| `refsys` → `orbittheory` | 1 (1) | `bodies.CR3BPFactory` → `propagation.numerical.cr3bp.CR3BPConstants` | **Moved down:** `CR3BPConstants`, which imports only `time` and `utils.Constants`, goes to `ferroastro-refsys` (O4) |
| `refsys` → `models` | 4 (4) | `data.DataContext`, `LazyLoadedDataContext`, `CompositeDataContext`, `ExceptionalDataContext` → `GravityFields`, `LazyLoadedGravityFields` | **Inverted:** the data context holds loaders through the loader trait of `ferroastro-refsys`; `ferroastro-models` registers the gravity-field loaders (O6) |
| `refsys` → `formats` | 1 (1) | `data.DataProvidersManager` → `files.rinex.HatanakaCompressFilter` | **Inverted:** the filter trait stays in `ferroastro-refsys`; `ferroastro-formats` registers the Hatanaka filter (O11a) |
| `flight` → `models` | 2 (2) | `NumericalPropagator`, `FieldNumericalPropagator` → `NewtonianAttraction` | **Moved down:** `NewtonianAttraction`, which imports only the force-model trait, spacecraft states, the time-derivatives equations, `TimeInterval` and `ParameterDriver`, goes to `ferroastro-flight` (O6) |
| `flight` → `models` | 11 (2) | `NumericalPropagator` → `AbstractDragForceModel`, `RadiationForceModel`, `InertialForces`, `Maneuver`, `ManeuverTriggerDetector`, `ResettableManeuverTriggers`, `maneuvers.jacobians` (`TriggerDate`, `MedianDate`, `Duration`, `MassDepletionDelay`); `EpochDerivativesEquations` → `ThirdBodyAttractionEpoch` | **Inverted:** the type tests become queries on the force-model trait in `ferroastro-flight` (O6), and the maneuver-Jacobian set-up becomes a trait there through which a force model supplies its own Jacobian-column generators; `ferroastro-models` implements both (third body in O6; drag, SRP, inertial forces and maneuvers in O7) |
| `flight` → `models` | 8 (8) | `ElevationDetector`, `GroundAtNightDetector`, their field forms, `AbstractElevationCrossingFunction`, `ElevationValueCrossingFunction`, `GroundAtNightEventFunction`, `MaskedElevationEventFunction` → `models.AtmosphericRefractionModel` | **Moved down:** the `AtmosphericRefractionModel` interface, with no Orekit imports, goes to `ferroastro-flight` (O5); its implementations stay in `ferroastro-models` (O10). These detectors stay in O5 |
| `flight` → `models` | 2 (1) | `propagation.events.FootprintOverlapDetector` → `EllipsoidTessellator`, `DivertedSingularityAiming` | **Moved up:** the detector goes to `ferroastro-models` with tessellation, in O10 instead of O5 |
| `flight` → `orbittheory` | 3 (2) | `GLONASSNumericalPropagator` and its builder → `GLONASSOrbitalElements`, `GNSSConstants` | **Moved up:** both go to `ferroastro-orbittheory` with the GNSS broadcast propagators (O8) |
| `orbittheory` → `estimation` | 17 (5) | the `propagation.conversion` builders (`PropagatorBuilder`, the abstract analytical, numerical, DSST and ephemeris builders) → `BatchLSModel`, `AbstractBatchLSModel`, `DSSTBatchLSModel`, `ModelObserver`, `ObservedMeasurement` | **Inverted:** the least-squares-model factory leaves the builder trait; `ferroastro-estimation` provides it as an extension trait implemented for each builder (O10) |
| `orbittheory` → `control` | 4 (4) | the Clohessy–Wiltshire and Yamanaka–Ankersen rendezvous classes → `LambertBoundaryVelocities`, `FieldLambertBoundaryVelocities` | **Moved down:** `control.heuristics.lambert`, which imports only `refsys`- and `flight`-level code (orbits, attitudes, states, `NumericalPropagator`), goes to `ferroastro-orbittheory` (O8) |
| `estimation` → `control` | 8 (2) | `IodGooding`, `IodLambert` → the Lambert solver classes | **Moved down:** as in the previous row |
| `formats` → `gnss` | 3 (3) | `SP3`, `SP3Parser`, `RinexClockParser` → `gnss.IGSUtils` | **Moved down:** `IGSUtils`, which imports only `data`, `errors`, `frames` and `utils`, goes to `ferroastro-formats` (O11a) |
| `formats` → `ssa` | 1 (1) | `files.ccsds.definitions.PocMethodType` → `ShortTermEncounter2DPOCMethodType` | **Inverted:** `PocMethodType` stays in `ferroastro-formats` without its method lookup; `ferroastro-ssa`, whose `ShortTermEncounter2DPOCMethodType` already imports `PocMethodType`, maps each value to its method (O13) |

## 4. Phases

Every crate follows ADR-0021 §4: an inventory-and-seam PR (docs), then `PARITY-CONTRACT.md` and the
pre-registered tolerance vectors, then the recorded corpus from the oracle, then leaf-first port
PRs, each ending green. Oracle families are the Java runner's output groups in the port oracle
image (`ci/oracles/orekit14`, ADR-0021 §5, D-8).

### O0 Governance and oracle

* **Scope:** the `ORK-xxx` requirement family (D-8) in
  `docs/requirements/ORK.md`, statuses `draft`; the separate port oracle image `ci/oracles/orekit14`
  (D-8; base image by digest, Orekit 14.0 and Hipparchus 5.0 jars by SHA-256, JDK by exact
  version, data by pinned commit and tree digest); the Java corpus runner skeleton (documented API
  only, files in and out, provenance header in every output); an `oracle: orekit14` entry in the
  manual `oracles` workflow with the byte-identical `check` job; the attribution-test template with
  the licence-grant check script (ADR-0021 §8); the lane-wide name-mapping index that collects each
  crate's PORTING.md table (D-6); terms research and founder approval (D-7, section 7) for the data
  families the first phases need (leap seconds, EOP), then their pins.
* **Crates:** none.
* **Oracle families:** a smoke family (one date, one frame transform) to prove the pipeline.
* **Exit:** the image builds reproducibly twice with the same digests of outputs; the smoke
  corpus regenerates byte-identically.
* **Rough size:** 5–8 PRs. **Prerequisite:** founder sign-off (given 2026-12-18, ADR-0021 D-9).
* **Status: exited 2026-12-25** on the merge of FA #108, the PR that adds the `oracle: orekit14` entry. First PR (lane scaffolding, no ported code): the `ORK`
  family ORK-001…ORK-006 in [`docs/requirements/ORK.md`](../requirements/ORK.md), registered in
  `tools/trace.py` and the vector schema; the image skeleton
  [`ci/oracles/orekit14`](../../ci/oracles/orekit14/README.md) (base image by digest, JDK 21 build
  fixed by that digest, the eight jars by SHA-256, `CorpusRunner.java` with a data-free
  `provenance` family; no data, no workflow entry); the licence-grant check script
  `tools/licence_grant_check.py` with fixture tests (it reproduces ADR-0021 §8's run on all of
  `src/main/java` at the 14.0 tag: 0 files without the grant, 4 keyword files, 17 Hipparchus
  files); and the name-mapping index [OREKIT-NAME-MAP.md](OREKIT-NAME-MAP.md). The leap-second and EOP pins
  are in `tests/data/MANIFEST.toml` (`usno-tai-utc`, `usno-finals-all`, `usno-finals2000a-all`;
  founder sign-off 2026-12-23). The smoke family (one date, one frame transform) is in the runner,
  with its corpus `ci/corpus/orekit14/orekit14-smoke.csv`, whose data rows are pinned by
  SHA-256 in `tools/tests/test_orekit14_smoke.py`. The `oracle: orekit14` entry of the manual
  `oracles` workflow, its `tools/oracles/run_oracles.sh orekit14` subcommand (with the host-side
  CI-003 manifest, `tools/oracles/orekit14_manifest.py`) and the `check` job's comparison with
  `ci/corpus/orekit14` are done (2026-12-24). The attribution-test template (ADR-0021 §8, ORK-002) is done: the checks are in
  `ferroastro_testdata::ork_attribution`, the per-crate test template is its
  `PORT_CRATE_TEST_TEMPLATE`, and `crates/ferroastro-testdata/tests/ork002_workspace.rs` runs the
  workspace check.
* **Exit evidence.** Founder decision, 2026-12-24: asked what counts as O0's exit evidence, the
  founder answered "Local host run (Recommended)": the recorded local run on the host with the
  pinned USNO copies is the exit evidence, and the GitHub `oracle: orekit14` dispatch stays opt-in
  (not in the default `all`) and is used while USNO serves the pinned bytes. The exit condition is
  therefore that local run: the run of `tools/oracles/run_oracles.sh orekit14` on the host that
  keeps the pinned USNO copies (`PTPI/fa-data`), at commit afffc4c66e867724d721665e0771ed0914a3903a,
  image `sha256:ee8137ffa5bd5470152a51fed30b327bf567b2b63268d4ee11a8c5e8a13c1609`, run twice on
  2026-12-25 with identical results: data-row SHA-256
  `87c773648e23da94b4b46f67ee2c4618325c981f2d6cbf69bd88d9a0857d279c`, the same as the committed
  corpus (`compare_goldens`: IDENTICAL), with valid CI-003 manifests. Exit criterion 1 ("the image
  builds reproducibly twice with the same digests of outputs") is also shown by FA #106's two runs
  and `--no-cache` rebuild with a different image digest, all with byte-identical data rows;
  criterion 2 ("the smoke corpus regenerates byte-identically") is the run above. The workflow
  dispatch is optional and not part of the exit.

### O1 Generic numerics in ferro-fidelity

* **Scope:** ferro-fidelity roadmap requests (ADR-0021 §7, D-5), each naming the published method and
  the Orekit callers that need it. ferro-fidelity writes each one **from papers**, under its own ADRs,
  roadmap and clean-room rule, and checks it against Hipparchus as an independent oracle; nothing is
  ported from Hipparchus. The requests: generic 3D vectors and rotations (quaternions), generic
  over `Real` so that double-double and `Dual` work (Q2, D-10),
  interpolation (Hermite, bilinear, splines) and polynomials, LU, SVD and eigen, the further ODE methods (classical RK, Higham–Hall,
  GBS, Adams–Nordsieck) with events and dense output beyond ferro-fidelity ADR-0012's first scope,
  nonlinear least squares, Kalman filters, Jacobi elliptic functions, correlated random vectors,
  and higher-order and multivariate duals by an amendment of ferro-fidelity ADR-0013, after
  ferro-fidelity ROADMAP step 11 lands the first-order dual (Q3, D-11). Every phase whose packages
  list 3D geometry in section 1 waits for the 3D geometry request; users of `UnivariateDerivative2` and `DerivativeStructure` wait for the dual
  amendment.
* **Crates:** ferro-fidelity's, not FerroAstro's.
* **Oracle families:** ferro-fidelity's evidence, with Hipparchus as an independent oracle; the O-lane
  re-checks only through its own corpora, with bands measured for the method (ADR-0021 §5).
* **Exit:** each piece is released at a ferro-fidelity commit FerroAstro pins (ADR-0017), before the
  O-phase that needs it.
* **Rough size:** about 15 ferro-fidelity steps, 40–60 PRs there. Runs alongside O2–O5; each later
  phase names the pieces it waits for.

### O2 Data-context core and time

* **Preparation (2026-12-25, founder decision "Orekit O1 prep in FA"):** the class inventory,
  the parity-contract draft, the requirement drafts and the ferro-fidelity dependency map for
  `ferroastro-refsys` (O2, O3) are in [orekit/REFSYS-PREP.md](orekit/REFSYS-PREP.md). Docs only;
  the crate, its `PORTING.md` and its code come with its first PR.
* **Founder decisions (2026-12-26, recorded in [orekit/REFSYS-PREP.md](orekit/REFSYS-PREP.md) §5):**
  O2 start "Start no-interp parts (Recommended)", so O2's first unit is `TimeOffset`, date and time
  components and the time scales that need no EOP, with no ferro-fidelity dependency; the
  interpolators and clocks follow ferro-fidelity step 13. O3 duals "Position/velocity first
  (Recommended)": position and velocity land first, acceleration when the ADR-0013 higher-order
  amendment lands. CR3BP "Move to O4 (Recommended)": the Lagrange and CR3BP frames move to O4.
* **Status (2026-12-29):** first unit merged (PR #121): the crate `ferroastro-refsys` with
  `TimeOffset`, `DateComponents` and `Month`, checked row by row against the `time-offset` (6 753
  rows) and `date-components` (7 095 rows) corpora (ORK-007). No row mismatches; 5 and 3 rows give
  the port's documented error instead of Orekit's value, the accepted divergence T-1 on non-ASCII
  Unicode digits (founder decision 2026-12-26, recorded in the crate's `PORTING.md`), and those
  counts are registered vectors. Next units: `TimeComponents`, `DateTimeComponents`, the
  time scales without EOP, then the leap-second loaders.

* **Scope:** the explicit data context's core (data providers, the loader trait, gzip and the other
  generic filters; the model, force and file loaders are not here, each later crate registers its
  own, which inverts the `data` cycle edges); the leap-second file loaders (pinned in O0);
  `TimeOffset` (exact integer seconds and attoseconds), absolute dates, date and time components,
  the time scales that need no EOP (TAI, TT, TDB, TCB, TCG, UTC, GPS, Galileo, BeiDou, GLONASS, QZSS,
  NavIC), clocks, time-stamped and shiftable interfaces, time interpolation; the moved-down GNSS
  identifier types (section 1).
* **Crates:** `ferroastro-refsys` (data context core, dates; wraps `ferroastro-time`).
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
  local orbital frames, transforms with rates and their interpolation, and the run-time frame tree
  for the frames that are dynamic (D-6).
  Hatanaka and the other format-specific filters come in O11.
* **Crates:** `ferroastro-refsys` (EOP, frames, UT1, GMST).
* **Oracle families:** `eop` (pinned IERS files), `time-scales-eop` (UT1, GMST), `frames-iers`
  (each convention, dated grid), `frames-equinox`, `frames-lof`, `transforms-rates`.
* **Exit:** families pass; the CIO chain agrees with M7's pyerfa evidence within the registered band.
* **Rough size:** 20–28 PRs. **Prerequisites:** O2; O0's EOP pins; M7 (ADR-0018) for the ERFA
  Earth-orientation chain; founder approval of the IERS-conventions jar tables' terms (D-7).

### O4 Bodies and Earth shape

* **Scope:** celestial bodies over `ferroastro-ephem`, one-axis ellipsoid, geodetic points,
  reference ellipsoid, geomagnetic models, field-of-view geometry, and the Lagrange (L1, L2), CR3BP
  rotating and two-body barycentric frames with their providers (moved from O3, founder decision
  2026-12-26). The geoid imports the gravity
  potential and is ported in O6.
* **Crates:** `ferroastro-refsys` (bodies).
* **Oracle families:** `bodies-ephem` (DE440 positions through Orekit's loader), `geodesy`,
  `geomagnetic`, `fov`.
* **Exit:** families pass; body positions also agree with `ferroastro-ephem`'s jplephem evidence.
* **Rough size:** 10–14 PRs. **Prerequisites:** O3; ferro-fidelity spherical geometry for FoV.

### O5 Orbits, state and the propagator core

* **Scope:** Cartesian, Keplerian, circular and equinoctial orbits and their Jacobians; spacecraft
  state and additional states and state covariance; basic attitude laws; the propagator trait, step
  handlers and sampling; the event framework and detector catalogue with the refraction-model trait
  its elevation detectors take (not `FootprintOverlapDetector`, which needs tessellation and moves
  to O10); Kepler propagator; bounded ephemerides; the moved-up state utilities (section 3).
* **Crates:** `ferroastro-flight` (core).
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
* **Crates:** `ferroastro-flight` (numerical), `ferroastro-models` (gravity, geoid).
* **Oracle families:** `numprop-gravity` (fixed scenarios and spans, per integrator), `sh-gravity`
  (pinned ICGEM field), `geoid`, `stm`.
* **Exit:** families pass at their registered bands; STM checked also against ADR-0020's oracles.
* **Rough size:** 20–28 PRs. **Prerequisites:** O5; ferro-fidelity ODE methods; ADR-0020's M5 work.

### O7 Non-gravitational forces and atmospheres

* **Scope:** drag with DTM2000, JB2006/JB2008, NRLMSISE-00, Harris–Priester and exponential models;
  space-weather readers (CSSI, MSAFE, JB2008 indices); SRP with eclipses; impulse and
  constant-thrust maneuvers and triggers; empirical accelerations; solid and ocean tides (FES2004
  only once its terms are confirmed).
* **Crates:** `ferroastro-models`.
* **Oracle families:** `atmosphere-density` (per model, grid of altitude and solar activity),
  `drag-srp`, `maneuvers`, `tides`.
* **Exit:** families pass; a model whose data family is not approved waits and is listed as such
  (D-7).
* **Rough size:** 22–30 PRs. **Prerequisites:** O6; founder approval of the data families (D-7).

### O8 Analytical theories

* **Scope:** Eckstein–Hechler, Brouwer–Lyddane, TLE parsing and SGP4/SDP4, GNSS broadcast
  propagators and the GLONASS numerical propagator, Intelsat, propagator conversion (fitting),
  covariance (state covariance itself is in O5), relative motion, CR3BP, the Lambert solvers (moved
  from O13, because relative motion and IOD import them).
* **Crates:** `ferroastro-orbittheory`.
* **Oracle families:** `sgp4` (Orekit's TLE cases plus a published verification set if its terms
  allow), `brouwer-eh`, `gnss-broadcast`, `conversion`, `cr3bp`.
* **Exit:** families pass.
* **Rough size:** 25–35 PRs. **Prerequisites:** O6 (Eckstein–Hechler, Brouwer–Lyddane,
  `J2DifferentialEffect` and their field forms import the gravity potential), and through it O5;
  ferro-fidelity least squares.

### O9 DSST

* **Scope:** the semi-analytical satellite theory with its mean-element and short-period terms.
* **Crates:** `ferroastro-orbittheory` (DSST).
* **Oracle families:** `dsst-mean`, `dsst-osculating`.
* **Exit:** families pass at registered bands.
* **Rough size:** 15–22 PRs. **Prerequisites:** O6, O7.

### O10 Estimation and Earth models

* **Scope:** measurements and modifiers, troposphere, ionosphere and weather models (not the SSR
  VTEC model, which imports `gnss.metric` and moves to O12), the atmospheric-refraction models,
  displacement models, tessellation with `FootprintOverlapDetector` (moved from O5),
  signal timing, GNSS attitude and antenna models with the ANTEX loader (moved from O12, because
  estimation imports them), batch least squares, Kalman (extended, unscented, semi-analytical), IOD
  (Gauss, Laplace, Gibbs, Lambert).
* **Crates:** `ferroastro-models` (Earth models), `ferroastro-estimation`.
* **Oracle families:** `measurements`, `tropo-iono`, `batch-ls` (recorded orbit-determination runs),
  `kalman`, `iod`.
* **Exit:** families pass; estimation results within registered bands and iteration counts exact.
* **Rough size:** 38–50 PRs. **Prerequisites:** O6–O9; O11a (estimation imports RINEX
  `ObservationData` and `ObservationDataSet`); ferro-fidelity nonlinear LS and Kalman; founder
  approval of the ITU-R P.834 and NeQuick jar tables' terms (D-7).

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
* **Crates:** `ferroastro-formats`.
* **Oracle families:** one per format: parse → re-write round trips and Orekit's parsed values;
  record order exact; error paths per malformed-input case. Orekit test-resource files are used only
  after their terms are checked and annotated in `REUSE.toml`.
* **Exit:** each format passes independently.
* **Rough size:** 40–55 PRs. **Prerequisites:** O11a: O5. O11b: O8 and O11a. O11c: O10. Within a
  group the formats are independent, so O11a can run in parallel with O6–O9 from O5 on, and O11b
  with O9 and O10 from O8 on.

### O12 GNSS

* **Scope:** metric messages (RTCM, IGS SSR), NTRIP client parsing (no live network in tests), the
  SSR VTEC ionosphere model, rflink, DOP, SEM and YUMA almanac parsers (the IGS utilities move to
  O11a, section 3).
* **Crates:** `ferroastro-gnss`.
* **Oracle families:** `gnss-messages` (recorded byte streams), `gnss-attitude`.
* **Exit:** families pass.
* **Rough size:** 12–18 PRs. **Prerequisites:** O8 (almanacs), O10, O11b.

### O13 SSA and control

* **Scope:** collision probability (Alfriend, Alfano, Chan, Foster, Patera, Laas), CDM metrics,
  encounter frames, indirect optimal control, relative control (the Lambert solvers are in O8).
* **Crates:** `ferroastro-ssa`, `ferroastro-control`.
* **Oracle families:** `collision-probability`, `control`.
* **Exit:** families pass; then the lane's closing PR records the denominator of every corpus and
  retires the side-by-side jobs (ADR-0021 §1).
* **Rough size:** 12–18 PRs. **Prerequisites:** O8 (covariance, relative motion, conversion),
  O11b (CCSDS CDM), and through them O6.

**Total:** roughly 200–300 FerroAstro PRs plus 40–60 in ferro-fidelity. O0–O6 is about a third of
the Orekit code (roughly 65 000 of about 210 000 code lines, from the table in section 1). Re-derived from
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

## 6. Decided questions

The question numbers are ADR-0021's. **Decided by the founder on 2026-12-18** (ADR-0021 D-5 to D-12):

* **Q1 Frames:** typed frames stay; a run-time frame tree only where Orekit needs dynamic frames.
* **Q4 Hipparchus:** Hipparchus itself is not ported; ferro-fidelity stays clean-room with Hipparchus as an independent
  oracle (ADR-0020 item 7 stands); Orekit is ported on ferro-fidelity's APIs, and missing generic
  numerics become ferro-fidelity requests written from papers (phase O1). The Orekit files based on
  Hipparchus code are ported as Orekit files, under the Orekit attribution and the pertinent Hipparchus
  NOTICE lines; Hipparchus is not an independent check of that logic (section 1, ADR-0021 §8).
* **Q5 Oracle image:** a separate, pinned `ci/oracles/orekit14` image; REF-006 keeps 13.1.9.
* **Q6 API shape:** idiomatic Rust names, `Result` errors, no global data context, a name-mapping
  table.
* **Q7 Crates:** fewer, larger crates first (section 3; nine is the maintainer session's reading), split later where a boundary proves itself.
* **Q8 Requirements:** one `ORK-xxx` family, `draft`, registered in O0.
* **Q10 Data terms:** agent research with links, founder approval per family by questionnaire,
  unclear families left out (section 7). The per-family answers of 2026-12-18 are recorded in
  [PR #93 comment 7857432425](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/93#issuecomment-7857432425); the Love-number file is not decided.

* **Sign-off of ADR-0021:** "Accept it"; ADR-0021 is `accepted` (D-9).
* **Q2 3D geometry:** "ferro-fidelity, clean-room". Generic 3D vectors and rotations (quaternions),
  generic over `Real` so that double-double and dual numbers work, written from papers under
  ferro-fidelity's clean-room rule; a ferro-fidelity roadmap request (D-10, phase O1).
* **Q3 Higher-order AD:** "Extend ff dual type". A ferro-fidelity ADR-0013 amendment for
  higher-order and multivariate duals, after ferro-fidelity ROADMAP step 11 lands the first-order
  dual (D-11, phase O1).
* **Q9 Capacity:** "Shared, lower priority". Small workflows run the lane, and the review lane
  reviews it after the ferro-fidelity steps and the M5/M7 PRs in its queue (D-12).

The record of D-9 to D-12 is the maintainer session's questionnaire of 2026-12-18. No question is open.

## 7. Data-terms table

Filled per family before its first fetch (ADR-0021 §9, D-7): an agent records the publisher's
published terms with links and the date read, and the founder approves or leaves the family out by
questionnaire. Nothing is fetched for a family until its row says "approved" (or, for CelesTrak, "allowed"). The founder's decisions
of 2026-12-18 are recorded in [PR #93 comment 7857432425](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/93#issuecomment-7857432425); each decision
cell below restates that record and nothing beyond it. The terms column is the research the
questions were based on.

| Family | Publisher | Needed from | Terms (links, date read) | Founder decision |
|---|---|---|---|---|
| Leap seconds | IERS / USNO | O0, O2 | US government factual table, no restrictive terms found (inferred); https://maia.usno.navy.mil/ser7, read 2026-12-18 | approved (USNO leap seconds): fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18) |
| IERS EOP (`finals.all`, `finals2000A.all`, C04) | IERS | O0, O3 | USNO finals: US government work; IERS C04 and Bulletins: free with citation in practice, no terms page found (inferred); https://maia.usno.navy.mil/ser7, https://datacenter.iers.org/data, read 2026-12-18 | approved (USNO EOP finals, IERS C04 and Bulletins): fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18) |
| IERS-conventions jar tables (1996, 2003, 2010) | IERS Conventions Centre | O3 | Technical-note data for implementers, no licence stated (inferred); https://iers-conventions.obspm.fr, read 2026-12-18 | approved (IERS Conventions tables): fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18); in-jar use inside the orekit14 oracle image only, pinned through the jar's SHA-256 and cited: "Allow in the oracle (Recommended)" (founder, 2026-12-24, for the O0 smoke family); the Rust port still fetches and pins them (O3) |
| Gravity fields | ICGEM (per model) | O6 | EIGEN-6S4 and EIGEN-6C4: CC BY 4.0 with DOI at GFZ Data Services (verified); `eigen-6s` as shipped in orekit-data: no licence found; NGA EGM96/EGM2008: US government public release (inferred); https://icgem.gfz.de/home, read 2026-12-18 | approved: EIGEN-6S4/6C4 (CC BY 4.0), chosen over orekit-data's `eigen-6s.gfc`, fetched and pinned from GFZ Data Services with CC BY attribution, and parity with Orekit is checked by running the Orekit oracle on the same file; NGA EGM96/2008: fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18) |
| MSAFE solar-flux tables | NASA | O7 | NASA (US government) work, no licence found (inferred); read 2026-12-18 | approved (NASA MSAFE): fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18) |
| CSSI space weather | CelesTrak | O7 | Freely available; usage policy limits query rate (verified), redistribution not stated; https://celestrak.org/usage-policy.php, read 2026-12-18 | allowed with at most one cached fetch per CI run (founder, 2026-12-18) |
| JB2008 `SOLFSMY.TXT`, `DTCFILE.TXT` | Space Environment Technologies | O7 | Download page now behind a login, terms not visible (verified); https://sol.spacenvironment.net/JB2008/, read 2026-12-18 | excluded from CI and the repository for now; the JB2008 model waits (founder, 2026-12-18) |
| DTM2000 coefficients | CNES/GRGS (to be traced) | O7 | No terms found; read 2026-12-18 | excluded from CI and the repository for now; the DTM2000 model waits (founder, 2026-12-18) |
| FES2004 ocean tides | AVISO | O7 | AVISO+ licence, registration required, internal use; one record says scientific use only (verified that the licence exists; scope for this file unclear); https://www.aviso.altimetry.fr/fileadmin/documents/data/License_Aviso.pdf, read 2026-12-18 | excluded from CI and the repository for now (the record names "the FES grids"); the ocean-tide model waits (founder, 2026-12-18) |
| ITU-R P.834 grids | ITU | O10 | Free download, "Copyright ITU, All Rights Reserved", no reuse grant found (verified); https://www.itu.int/rec/R-REC-P.834-9-201712-I/en, read 2026-12-18 | excluded from CI and the repository for now (the record names "the ITU text", asked as the ITU-R P.834 text); its model waits (founder, 2026-12-18) |
| NeQuick coefficients (CCIR, MODIP) | ITU-R P.531 / EU Galileo OS ICD (to be traced) | O10 | Not verified; https://www.gsc-europa.eu, read 2026-12-18 | excluded from CI and the repository for now; the NeQuick model waits (founder, 2026-12-18) |
| Love-number file | (to be traced) | O7 | not yet researched | pending: not decided (not researched yet) |
| JPL DE ephemerides, NAIF kernels | JPL SSD, NAIF | O0, O4 | JPL/Caltech work, no explicit data licence found, widely redistributed (inferred); https://ssd.jpl.nasa.gov/planets/eph_export.html, https://naif.jpl.nasa.gov/naif/rules.html, read 2026-12-18 | approved (JPL DE440, NAIF kernels): fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18) |
| Klobuchar coefficients | IS-GPS-200 (US government) | O10 | Public domain (inferred) | approved (Klobuchar from IS-GPS-200): fetch and pin in CI, SHA-256 pins, never vendored, each source cited (founder, 2026-12-18) |
