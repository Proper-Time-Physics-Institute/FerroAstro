<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# `ferroastro-refsys` preparation: inventory, parity contract draft, requirement drafts

**Status:** planning, docs only (founder decision 2026-12-25, questionnaire answer "Orekit O1 prep
in FA"). No Rust code, no crate directory and no `PORTING.md` are created yet. A crate's first PR
adds those, and the ORK-002 attribution test requires derived files once a `PORTING.md` names
Orekit. This note feeds that first PR.

**What "O1 prep" covers.** In [OREKIT-PORT-PLAN.md](../OREKIT-PORT-PLAN.md), phase O1 is the
ferro-fidelity numerics. It produces no FerroAstro crate. The first FerroAstro port crate is
`ferroastro-refsys`, built in O2 (data-context core and time) and O3 (EOP and frames); it also
takes O4 (bodies and Earth shape). This note prepares `ferroastro-refsys` for O2 and O3 only,
while ferro-fidelity builds the O1 pieces those phases wait for.

**Sources.** Class names come from the listing of the pinned `orekit-14.0.jar` (the oracle image's
jar, Apache-2.0; SHA-256 prefix `14a2095c1b946b1e`). Scope comes from the plan's §1 and §4.
No Orekit method body was read, and Hipparchus was not consulted (ADR-0021 D-5).

## 1. Inventory

Counts are top-level public types in the jar: inner and anonymous classes are left out, and so is
`package-info`. *Field twin* means an Orekit `Field*` type that collapses into the generic Rust
item with its `double` twin (ADR-0021 §10). Phases follow the plan.

| Orekit package | Types | Rust module (proposed) | Phase | Collapses (Field twins) |
|---|---:|---|---|---|
| `data` (context, providers, crawlers, filters, loaders) | 23 | `refsys::data` | O2 | — |
| `data` (nutation and Poisson series: `PoissonSeries`, `PoissonSeriesParser`, `SeriesTerm` and its 5 term kinds, `PolynomialNutation`, `PolynomialParser`, `NutationCodec`, `DelaunayArguments`, `BodiesElements`, `FundamentalNutationArguments`, and the two Field twins) | 16 | `refsys::iers::series` | O3 | `FieldDelaunayArguments`, `FieldBodiesElements` |
| `time` (dates, `TimeOffset`, components, scales without EOP, leap-second loaders, interpolators, selectors) | 64 | `refsys::time` | O2 | `FieldAbsoluteDate`, `FieldGNSSDate`, `FieldTimeStamped`, `FieldTimeShiftable`, `FieldTimeInterpolator`, `FieldTimeStampedPair`, `FieldChronologicalComparator`, `TimeStampedField`, `TimeStampedFieldHermiteInterpolator`, `AbstractFieldTimeInterpolator` |
| `time` (`UT1Scale`, `GMSTScale`) | 2 | `refsys::time` | O3 | — |
| `time` (`AbstractCcsdsTimeCode` and the two CCSDS codes) | 3 | `refsys::time::ccsds` | O2 | — |
| `time.clocks` | 22 | `refsys::time::clocks` | O2 | 9 `Field*` twins |
| `frames` (EOP: `EOPHistory`, `EOPEntry`, `PoleCorrection`, `PredictedEOPHistory`, the fitters, every EOP loader and parser, `EopDataType`, `EOPOrigin`, `ITRFVersion`, `ITRFVersionLoader`, `ItrfVersionProvider`) | about 22 | `refsys::eop` | O3 | `FieldPoleCorrection` |
| `frames` (frame tree, transforms, providers: GCRF/CIRF/TIRF/ITRF, MOD/TOD/GTOD/TEME/Veis, EME2000, ecliptic, Helmert, versioned ITRF, caching and interpolating providers, `FramesFactory`, `Predefined`) | about 44 | `refsys::frames` | O3 | `FieldTransform`, `FieldStaticTransform`, `FieldKinematicTransform`, `FieldTransformGenerator`, `FieldCachedTransformProvider`, `FieldBasedTransformProvider` |
| `frames` (topocentric, local orbital, `LOF`, `LOFType`, `LocalMagneticFieldFrame`) | 6 | `refsys::frames::local` | O3 | — |
| `frames` (Lagrange and CR3BP: `L1Frame`, `L2Frame`, their providers, `CR3BPRotatingFrame`, its provider, `TwoBodiesBaryFrame` and its provider) | 8 | `refsys::frames::cr3bp` | O4 (founder decision 2026-12-26) | — |
| `frames.encounter` | 6 | — | O13 (SSA), not this crate | — |
| `utils` (coordinates: `PVCoordinates`, `AngularCoordinates`, their time-stamped and absolute forms, their Hermite interpolators, `CartesianDerivativesFilter`, `AngularDerivativesFilter`, the PV providers) | about 25 | `refsys::coords` | O3 | 11 `Field*` twins |
| `utils` (`IERSConventions`, `Constants`, `TimeSpanMap`, the time-stamped caches, `SortedListTrimmer`, `ImmutableTimeStampedCache`, `InterpolationTableLoader`, `LoveNumbers`, `OrekitConfiguration`, `ExpungePolicy`, `DoubleArrayDictionary`, `DataDictionary`) | about 21 | `refsys::iers`, `refsys::util` | O2 (caches, `TimeSpanMap`), O3 (IERS conventions) | `FieldTimeSpanMap`, `FieldTimeStampedCache`, `ImmutableFieldTimeStampedCache`, `FieldSortedListTrimmer`, `FieldDataDictionary`, `FieldArrayDictionary` |
| `utils` (the rest: drivers, units, formatting, multiple shooting, Legendre, occultation, tracking, elevation mask, Lagrangian points, extended position providers) | about 50 | — | O4–O13 per plan §1 | — |

**Size for O2 and O3:** about 240 top-level types (39 in `data`, 69 in `time`, 22 in `time.clocks`,
about 72 in `frames` and about 46 in `utils`). After Field twins collapse, there are about
200 Rust items. Rows marked "about" are hand-classified from the class names and are checked
again in the crate's first PR. The plan estimates 14–20 PRs for O2 and 20–28 for O3.

**Reuse rule (ADR-0021 §6).** `refsys::time` wraps `ferroastro-time`, a ladder crate. That crate
is never edited from Orekit source (REF-006). Each wrapped quantity's parity is recorded as the
ladder value against Orekit.

## 2. Dependency map on ferro-fidelity

| `ferroastro-refsys` need | Orekit types | ferro-fidelity piece | Status (2026-12-25) |
|---|---|---|---|
| Hermite interpolation with derivatives (time-stamped values, clock offsets, PV and angular coordinates, transforms) | `TimeStamped*HermiteInterpolator`, `ClockOffsetHermiteInterpolator`, `TimeStampedPVCoordinatesHermiteInterpolator`, `TimeStampedAngularCoordinatesHermiteInterpolator`, `InterpolatingTransformProvider` | step 13, `ferro-fidelity-interp` (ADR-0019, Hermite with derivatives) | designed; 13.1 in progress |
| Lagrange or polynomial evaluation (EOP interpolation, polynomial nutation, polynomial clock models) | `EOPHistory`, `PolynomialNutation`, `PolynomialClockModel` | step 13 (Horner with derivatives, barycentric Lagrange) | designed |
| 3D vectors, rotations (quaternions), angular velocity, composition | `Transform`, `StaticTransform`, `KinematicTransform`, `AngularCoordinates`, `PVCoordinates`, every frame provider | step 14, `ferro-fidelity-geom` (ADR-0020) | designed; 14.1 in progress |
| First-order derivatives on the Field twins | the `Field*` types above | step 11, `ferro-fidelity-dual` | merged |
| Second-order derivatives (`UnivariateDerivative2`: acceleration in PV coordinates, angular acceleration) | `PVCoordinates` (acceleration), `AngularCoordinates` (rotation acceleration) | ADR-0013 amendment for higher-order duals (plan O1, Q3, D-11) | not started |
| Double-double where Orekit uses `TimeOffset` arithmetic | `TimeOffset`, `AbsoluteDate` | exact integer seconds plus attoseconds in Rust; no ferro-fidelity piece needed | — |

**Order.** O2 can start once step 13 is released at a pinned ferro-fidelity commit; `TimeOffset`,
components and scales need no interpolation and can come first. O3 also needs step 14, plus
second-order duals for the full `PVCoordinates` and `AngularCoordinates`. Without those duals, O3
can land position and velocity, with acceleration following. This is founder question 2 below.

## 3. Parity contract draft (moves to `crates/ferroastro-refsys/PARITY-CONTRACT.md` in the crate's first PR)

Format: the four questions of ORK-003 and ADR-0021 §5, as in
`crates/ferroastro-erfa/PARITY-CONTRACT.md`.

- **Source implementation:** Orekit 14.0 (Apache-2.0), commit `884e7fd`, run as the `orekit14`
  oracle (ORK-004). Data comes from the pinned USNO, IERS and leap-second products only (ORK-005).
- **End state:** A (replacement), meaning a pure Rust crate. Orekit stays only as the oracle inside
  its image.
- **1. Unit of parity:** a public Rust item against the matching Orekit call on a recorded input in
  an `orekit14` corpus family. The families are the plan's O2 and O3 families: `data-loading`,
  `time-scales`, `time-components`, `time-offset`, `gnss-ids`, `eop`, `time-scales-eop`,
  `frames-iers`, `frames-equinox`, `frames-lof` and `transforms-rates`.
- **2. Acceptable differences (closed list):**
  - (a) Floating-point results within the registered band for quantities that run through
    ferro-fidelity's clean-room numerics. These are interpolation and rotations, plus the IERS
    series, where summation order differs.
  - (b) Error kinds become Rust `Result` values with stable `FA-E` codes, mapped one to one in
    `PORTING.md`.
  - (c) The Field twins collapse into generic items.
  - (d) Orekit's global `DataContext.getDefault()` becomes an explicit context argument (D-6).
- **3. Unacceptable differences (must match exactly):**
  - integer outputs: leap-second counts, `TimeOffset` seconds and attoseconds, date components,
    GNSS week and second;
  - the error versus success outcome on every corpus input, and the input domain;
  - discrete results, such as which EOP entry, which ITRF version, and which frame in a tree walk;
  - ordering of iterated data;
  - parsing results for valid and invalid strings.
- **4. Measurement:**
  - **Quantity and denominator:** per quantity, the absolute difference, in seconds for times and
    radians for angles, plus metres and m/s for transformed points.
  - **Tolerance classes:** exact for the integer outputs in point 3; ULP-bounded where both sides
    compute the same closed form; a band measured on a pilot run for the class (a) quantities,
    registered as vectors with provenance before the code they bound (ORK-003).
  - **Corpus:** dated grids across every leap second from 1972 to the last pin, plus the EOP span
    of the pinned finals file.
- **Triage:** outcomes (2) and (3) of ADR-0021 §5 are the contract owner's decisions. They are
  recorded here with date and reason.

## 4. Requirement drafts (registered in ORK.md by the crate's first PR, next free numbers)

These follow ORK.md's rule that per-crate requirements come with the crate. Their statements:

- **ORK-007 (draft): `ferroastro-refsys` time parity (O2).** Every O2 public item SHALL agree with
  the `orekit14` corpus families `data-loading`, `time-scales`, `time-components`, `time-offset`
  and `gnss-ids`:
  - exactly for integer, discrete and parsing outputs;
  - within the registered class for every other quantity.

  Every time scale SHALL be reachable from an explicit data context, without global state.
  Verification: test. Criticality: high.
- **ORK-008 (draft): `ferroastro-refsys` EOP and frames parity (O3).** Every O3 public item SHALL
  agree with the families `eop`, `time-scales-eop`, `frames-iers`, `frames-equinox`, `frames-lof`
  and `transforms-rates` within its registered class. The CIO chain SHALL agree with M7's pyerfa
  evidence within the registered band. Every IERS table SHALL be fetched from its publisher and
  pinned (ORK-005, founder decision 2026-12-24). Verification: test. Criticality: high.
- **ORK-009 (draft): ferro-fidelity pins before port code.** A `ferroastro-refsys` module that
  uses interpolation, rotations or duals SHALL land only after the ferro-fidelity step it needs is
  released at a commit FerroAstro pins (ADR-0017). Its PR SHALL name that pin. Verification:
  inspection. Criticality: medium.

## 5. Open founder questions

These are recorded for the maintainer's questionnaire; this note does not decide them.

1. Where O2 starts: either O2 starts with the parts that need no interpolation (`TimeOffset`,
   components, scales) before ferro-fidelity step 13 is released, or the whole of O2 waits for
   step 13.
2. Whether O3 waits for second-order duals, or lands position and velocity first with acceleration
   when the ADR-0013 amendment lands.
3. Whether the Lagrange and CR3BP frames move from O3 to O4, as section 1 proposes, since they need
   bodies.

**Founder answers (2026-12-26), quoted:**
1. O2 start: "Start no-interp parts (Recommended)". O2's first unit is `TimeOffset`, the date and
   time components and the time scales that need no EOP, with no ferro-fidelity dependency.
2. O3 duals: "Position/velocity first (Recommended)".
3. CR3BP: "Move to O4 (Recommended)".
