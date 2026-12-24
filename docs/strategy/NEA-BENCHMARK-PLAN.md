<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Relativistic near-Earth-asteroid benchmark on MPC and Rubin data (design)

**Status: decided by [ADR-0022](../adr/0022-relativistic-nea-benchmark.md) (proposed 2026-12-21);
requirements [NEA-001…NEA-006](../requirements/NEA.md).** This is the long-form plan; the ADR holds the
decisions, as ADR-0021 does for [OREKIT-PORT-PLAN.md](OREKIT-PORT-PLAN.md). The founder chose on
2026-12-21, in the maintainer session's questionnaire (answer "In parallel now"), to start the design
now, in parallel with ferro-fidelity's remaining steps and at lower priority, and answered
NEA-Q1…NEA-Q5 the same day, and settled published outputs ("Results yes, data no")
([section 9](#9-decided-questions); ADR-0022 D-1…D-7). The maintainer recorded the answers on PR #100
([comment](https://github.com/Proper-Time-Physics-Institute/FerroAstro/pull/100#issuecomment-7912197486)); the founder may confirm them there. This plan adds no code, no data and no
`tests/data/MANIFEST.toml` entry. Its input is the scoping note of 2026-12-20 (the institute's research note `2026-12-20-rubin-lsst-scoping.md`, kept in the
maintainer's research notes, not in this repository; 28 sources, all retrieved 2026-12-20). Facts
taken from it carry its source numbers in the [sources list](#10-sources); figures marked
"maintainer measurement" are the maintainer's own measurement of the public X05 dump [11] on
2026-12-20, recorded in that note.

## 1. Goal

Build an open, reproducible orbit-determination pipeline in FerroAstro for optical astrometry of
near-Earth asteroids (NEAs), and use it to measure relativistic and non-gravitational signals:

1. **Benchmark:** fit about 30 low-perihelion, high-eccentricity NEAs from Minor Planet Center (MPC)
   observations, including those of the Vera C. Rubin Observatory (observatory code X05), in three
   dynamical models: Newtonian, 1PN (PPN β = γ = 1), and 1PN plus the solar quadrupole J₂. Every
   model also fits the Yarkovsky transverse parameter A₂.
2. **Validation:** reproduce the A₂ values published by JPL's Small-Body Database (SBDB) and ESA's
   NEO Coordination Centre (NEOCC), and the relativistic signal as the χ² difference between the
   Newtonian and 1PN fits and as the shift in the perihelion rate ω̇.
3. **Pipeline check:** a joint fit of PPN β and solar J₂ over all objects, framed as validation of
   the pipeline against published bounds, not as a competitive bound.

The scoping note found **no published LSST-specific forecast of PPN β, γ or solar J₂ from asteroid
perihelion precession** [note §5]. Related work exists: masses from mutual encounters [19], β–J₂
prospects from NEA radar and optical data [20], a Gaia forecast of σJ₂ ≈ 9×10⁻⁸ and σβ ≈ 2×10⁻⁴
with the warning that omitting solar Lense–Thirring biases both [21], and Yarkovsky detections
[22–24]. A forecast for Rubin, produced by this pipeline, is a possible later result; it is out of
scope here (NEA-Q5: a separate later study).

**Why it fits FerroAstro.** The flagship is the Mercury precession ladder (MISSION.md). NEAs with
small perihelia are its natural extension: (1566) Icarus has a perihelion advance from general
relativity of about 10″ per century, from Δω = 6πGM/[c²a(1 − e²)] per orbit. FerroAstro already
has the 1PN force models with free β and γ (`SchwarzschildPpn`, the EIH model with PPN β, γ), the
solar J₂ and Lense–Thirring terms, and DE440 reading. ferro-fidelity has merged the numerics the
fits need: dense least squares (its ROADMAP step 7, e.g. PRs #48, #67, #72), the ODE layer with
variational equations (step 10, PRs #73–#81) and dual-number Jacobians (step 11, PRs #83–#90).
FerroAstro does **not yet consume** them: its workspace pins only `ferro-fidelity-real` (ADR-0017),
and the adapter to the ODE layer is planned by ADR-0020 (NUM-026), not built.

## 2. Scope

**In scope:** optical astrometry (right ascension, declination) from the MPC, every observatory, with
X05 reported separately (NEA-Q3); the observer position from the MPC observatory-code table and Earth
orientation; the observation model (light time, aberration, gravitational deflection); weighting,
debiasing and outlier rejection; batch least squares with variational partials; the three
dynamical models with A₂; the comparison with SBDB and NEOCC.

**Out of scope:** discovery, linking or orbit identification; Rubin data other than what reaches the
MPC (data rights, scoping note §1); photometry; Kalman filtering; spacecraft; radar (NEA-Q4: a later
extension).

**Relation to the Orekit port lane.** The lane's O10 (`ferroastro-estimation`: measurements, batch
least squares) and O3 (`ferroastro-refsys`: EOP, UT1, topocentric frames) cover parts of this
pipeline for Earth satellites (OREKIT-PORT-PLAN.md). The benchmark needs only a heliocentric subset
and could reach a result long before O10. The design therefore builds the subset in the ladder's
style and names, for each capability, the Orekit item that would later share or replace it
(section 5); it does not derive code from Orekit outside the port lane (AGENTS.md rule 7).

**Clean room.** This design was written from the scoping note's sources, this repository and the
papers it cites; no REBOUND, REBOUNDx, ASSIST, Swiftest, GSL, Numerical Recipes or SOFA source and
no Orekit source was read (AGENTS.md rule 7). Code for the sub-steps below follows the same rule:
outside the Orekit port lane, nothing is derived from Orekit.

## 3. Object selection

Selection is pre-registered (a vector file listing the designations and the rule) before any fit.
Proposed rule, all values from SBDB at a stated retrieval date:

* perihelion distance q < 0.35 au and eccentricity e > 0.6, so that the 1PN perihelion advance is
  several arcseconds per century or more (the exact threshold is fixed when the rule is
  registered);
* numbered objects with an observation arc of at least 20 years and at least 200 optical
  observations, so that the fit is well conditioned before Rubin data are added;
* at least one X05 observation in the MPC at the retrieval date (since every observatory
  is used, NEA-Q3, this condition only ranks the candidates; a maintainer design choice, not a
  founder decision);
* SBDB lists an A₂ value (for the validation of step 2).

Candidates to check against the rule include (1566) Icarus, (3200) Phaethon, (5786) Talos,
(66391) Moshup, (137924) 2000 BD19, (155140) 2005 UD and (394130) 2006 HY51 (orbital elements to be
confirmed from SBDB when the rule is registered); the final list is whatever the rule yields, capped
at about 30 by arc length. Applied to an SBDB query of 2026-12-24, the rule yields 26 objects; Talos,
2005 UD and 2006 HY51 drop out for lack of an SBDB A₂ ([list](NEA-OBJECT-SELECTION-PROPOSAL.md), approved by the founder 2026-12-24: "Approve all 26 (Recommended)"; Phaethon, 2001 ME1 and 2005 UY6 flagged in the report).

## 4. Data and pinning

This design fetched and pinned no data. Sub-step B1 pins them one product at a time; the first pin,
`mpc-obscodes` (snapshot of 2026-12-24), was signed off by the founder 2026-12-23. Each product below gets a
`tests/data/MANIFEST.toml` entry, fetched on demand and never committed, like the JPL products; the
MANIFEST is part of the human-owned meta surface (ORG-011), and agent-taken pins await human
confirmation (REF-001 notes), so each entry needs the founder's sign-off. Downloaded files are never
committed (LIC-003) and, while redistribution terms are open, never bundled in released artifacts,
as DEP-017 requires for the JPL products. Results derived from MPC data may be published only as
fitted parameters, uncertainties, residual statistics and digests, never as the observations or
per-observation residual tables (ADR-0022 D-7, NEA-002).

| Product | Source | Volume | Pinning | Terms |
|---|---|---|---|---|
| Observations of the selected objects (ADES 2022 XML) | MPC Observations API `get-obs`, one designation per request, 5 requests/s [9] | 10⁴–10⁵ rows, under 100 MB [note §6]; measured 2026-12-24: 26 files, 20,926,074 bytes, 37,660 optical rows | One file per object, retrieved on a stated date, SHA-256 per file; a live service, so a dated snapshot like the IERS C04 pin (ADR-0018) | MPC states its database is "freely available to the public" [10]; no explicit licence found; acknowledgement "the IAU Minor Planet Center" customary [14]. Download-only, never committed or redistributed, credit the IAU Minor Planet Center (NEA-Q2, NEA-002) |
| Rubin-only X05 observations | Asteroid Institute dump `obs_sbn_X05_full.csv.gz` [11] | 938 MB compressed, 8.55 M rows (maintainer measurement of [11], 2026-12-20) | Only if X05 rows beyond what `get-obs` returns are needed; dated snapshot, SHA-256 | As the MPC (NEA-Q2, NEA-002) |
| Observatory codes and parallax constants | MPC ObsCodes API | under 1 MB | Dated snapshot, SHA-256 | As the MPC |
| SBDB orbit and A₂ for each object | JPL SBDB API | under 1 MB | Dated snapshot per object; the values become vector rows with retrieval date | JPL terms (as the DE440 products) |
| NEOCC A₂ values | ESA NEOCC | under 1 MB | As SBDB | Checked 2026-12-24: ESA general terms allow personal non-commercial use only; redistribution, derivative works and publication need ESA's prior written authorisation (NEA-OBJECT-SELECTION-PROPOSAL.md). Not downloaded. Founder decision 2026-12-24: "SBDB only (Recommended)"; no NEOCC values are published |
| Star-catalogue debiasing table | Farnocchia et al. 2015 [27]: JPL SSD `ftp/ssd/debias/debias_2014.tgz` (7.7 MB); the Gaia-era successor `debias_2018.tgz` (9.9 MB) | a few MB | Dated snapshot, SHA-256 | No terms stated by JPL (checked 2026-12-24), the same open item as the other JPL products. Founder decision 2026-12-24: "2018 Gaia-era (Recommended)": pinned `jpl-debias-2018` (snapshot 2026-12-24, provenance confirmed from its README: Eggl et al. 2020, BIAS_VERSION 3.0, Gaia-DR2 reference), signed off by the founder 2026-12-24; the 2014 table named for comparison |
| Earth orientation | IERS EOP 20 C04 | — | Already pinned (`iers-eop-20-c04`, 2026-12-19) | Existing pin |
| Planetary ephemeris | DE440 | — | Already pinned | Existing pin |

The ADES fields used are `obstime`, `ra`, `dec`, `rmsra`, `rmsdec`, `rmscorr`, `astcat`, `stn` and
the status flag. For X05, the maintainer's own measurement of the public dump [11] on 2026-12-20
(recorded in the research note) found a median reported per-coordinate uncertainty of 46 mas
(1-in-20 sample), Gaia DR3 as reference catalogue for 99.1% of rows, and `rmstime` set on only
3,206 of 8.55 M rows.

## 5. Capability gap

State of `origin/main` on 2026-12-21. "Exists" means a tested implementation in the repository;
"partial" means a related implementation that needs extending; "missing" means nothing yet.

| Capability | State | Where today | Orekit lane item that covers it |
|---|---|---|---|
| Planetary ephemeris (DE440, SPK) | exists | `crates/ferroastro-ephem` (`spk.rs`, `daf.rs`) | O4 bodies over `ferroastro-ephem` |
| Time scales UTC, TAI, TT, TDB | exists | `crates/ferroastro-time`, `crates/ferroastro-erfa` (`tai_tt.rs`, `tdb_tt.rs`, `dtdb.rs`) | O2 |
| UT1, Earth rotation, polar motion, GCRS ↔ ITRS | missing (planned) | M7 (ADR-0018, PHY-024…027); vectors merged, port not started | O3 |
| EOP ingestion | partial | C04 snapshot pinned (`tests/data/MANIFEST.toml`); reader planned in M7 | O3 `eop` |
| Observatory positions from MPC parallax constants | missing | — | O3 topocentric frames, O4 geodetic points |
| Asteroid dynamics: Sun, planets, Moon, 1PN with free β, γ | exists | `crates/ferroastro-forces` (`relativity.rs` `SchwarzschildPpn`), `crates/ferroastro-eih` | O6 (different scope) |
| Solar J₂ and solar Lense–Thirring | exists | `crates/ferroastro-forces` (`SolarJ2`, `SolarLenseThirring`) | — |
| Perturbing asteroid masses (sb441-n373 set) | exists | `crates/ferroastro-system/src/small_bodies.rs` (provisional while OI-24 is open) | — |
| Yarkovsky A₂ (transverse 1/r² model) | missing | — | O7 empirical accelerations (related, not the same model) |
| Integration with variational equations (STM, ∂/∂parameters) | missing in FerroAstro; provided by ferro-fidelity | `ferro-fidelity-ode` (ff step 10, PRs #73–#81), not yet a FerroAstro dependency; adapter planned by ADR-0020 (NUM-026) | O5/O6 STM and Jacobians |
| Force-model Jacobians | partial | Analytic Jacobians not yet written; `ferro-fidelity-dual` (ff step 11, PRs #83–#90, not yet a FerroAstro dependency) can produce them through generic `Real` code | O6 |
| Iterated light time | missing | — | O10 signal timing |
| Stellar aberration | missing | — | O10 measurement modifiers |
| Gravitational light deflection (Sun, planets) | missing | — | O10 (not in Orekit's optical model at mas level; to check) |
| ADES parsing | missing | — | O11 file formats (ADES not in Orekit; to check) |
| Star-catalogue debiasing (Farnocchia et al. 2015) | missing | — | none |
| Weighting (Vereš et al. 2017; X05 `rms*`/`rmscorr` with a fitted inflation factor, SITCOMTN-180 [16]) | missing | — | O10 measurement weights (different scheme) |
| Outlier rejection (χ² thresholds, Carpino et al. 2003 style) | missing | — | O10 batch least squares outlier filter |
| Batch weighted least squares | partial | `ferro-fidelity-lsq` (ff step 7; QR, covariance, whitening; not yet a FerroAstro dependency); `crates/ferroastro-precession/src/lsq.rs` is a private fit, not reusable | O10 batch least squares |
| Iteration control (Gauss–Newton or Levenberg–Marquardt) | missing | — | O10; ferro-fidelity nonlinear LS (O10 prerequisite) |
| Radar delay and Doppler | missing | — | O10 measurements (range, range rate) — later extension (NEA-Q4) |

## 6. Evidence plan

In the repository's style (ADR-0004, ADR-0015): every expected value is a pre-registered row with
source, citation, tolerance and rationale, merged before the code it tests.

* **Unit level, per capability.** Light time, aberration, deflection and topocentric positions each
  get a vector file whose rows come from an independent oracle: pyerfa 2.0.1.5 where ERFA has the
  routine (aberration `ab`, deflection `ld`, `ldsun`), JPL Horizons observer ephemerides for
  end-to-end apparent positions at a pinned set of epochs, and closed forms for the iterated
  light-time solution on a two-body test. Tolerance class: a stated bound in mas per routine, set
  from the oracle's own precision.
* **Observation model end to end.** For each selected object at a pinned set of epochs, the
  predicted astrometric RA/Dec from SBDB's orbit through FerroAstro's model, compared with Horizons'
  astrometric RA/Dec for the same orbit solution. Tolerance class: a few mas, to be calibrated on a
  pinned pilot set.
* **Fits.** For each object and model: the fitted elements and A₂ against SBDB and NEOCC within
  their published 1σ (tolerance class: k·σ_published with k fixed in advance); the number of
  observations kept after outlier rejection as an exact count; the χ² of each model; the
  Newtonian–1PN Δχ² and the ω̇ shift against the analytic 1PN advance within a stated relative band.
* **Reproducibility.** A digest of the fit outputs per object, as the digest sets of ferro-fidelity,
  so that any change is visible.
* **Oracle independence.** Horizons and SBDB are external truth; pyerfa is the existing ERFA oracle;
  Orekit is not used as an oracle here unless the port lane reaches O10 (REF-006 keeps the ladder
  crates free of Orekit-derived code).

## 7. Milestones (sub-steps)

Each sub-step is one or more PRs; the order follows the evidence rule (vectors before code).

| Sub-step | Content | Needs |
|---|---|---|
| B0 | ADR-0022 and the `NEA` family (founder decisions NEA-Q1–NEA-Q5, 2026-12-21) | — |
| B1 | Data pins (section 4), founder sign-off on each MANIFEST entry | NEA-Q2, NEA-Q3 |
| B2 | Object selection as a pre-registered vector file | B1 (SBDB snapshot) |
| B3 | Earth orientation subset and observatory positions | M7 port (ADR-0018) or its subset |
| B4 | Observation model: light time, aberration, deflection; vectors then code | B3 |
| B5 | ADES reader, weighting, debiasing, outlier rejection | B1 |
| B6 | Variational equations through the ferro-fidelity ODE adapter (ADR-0020) and force-model Jacobians through `ferro-fidelity-dual`; Yarkovsky A₂ force | ff steps 10–11 merged there; FerroAstro dependency pins and the ADR-0020 adapter (not built) |
| B7 | Batch least squares on `ferro-fidelity-lsq` with Gauss–Newton iteration | B4–B6 |
| B8 | Fits of the selected objects, the three models; validation rows against SBDB/NEOCC | B2, B7 |
| B9 | Joint β–J₂ fit as pipeline validation; report | B8 |

## 8. Risks

From the scoping note, with the mitigation proposed here:

* **Short Rubin arc.** Rubin data are still sparse in time; most X05 rows are 2025 commissioning
  data [note §3]. Mitigation: the fits rest on the full MPC arc; X05 rows add weight, and their
  effect is reported separately.
* **Understated Rubin errors.** SITCOMTN-180 finds the pipeline's positional uncertainties too
  small [16]. Mitigation: a fitted inflation factor for X05, registered with its derivation.
* **Degeneracy of β, J₂ and A₂.** They correlate strongly and need a spread of orbits to separate
  [20]; omitting solar Lense–Thirring biases β and J₂ [21]. Mitigation: A₂ per object, solar
  Lense–Thirring in the 1PN model, and the joint fit framed as validation.
* **MPC schema in beta and no explicit data licence.** Mitigation: dated snapshots pinned by
  SHA-256; the observations and per-observation residuals never published (ADR-0022 D-7, NEA-002).
* **Prior coverage by JPL and NEOCC.** The A₂ and orbit results reproduce published work.
  Mitigation: the contribution is the open, reproducible pipeline and, later, a Rubin forecast.
* **Dependency on M7.** Earth orientation is planned as M7 after the ladder milestones (ADR-0018).
  Mitigation: B3 may port only the subset the benchmark needs (ERA, polar motion, the CIO chain),
  if the founder moves it forward (a later decision).

## 9. Decided questions

Answered by the founder on 2026-12-21 in the maintainer session's questionnaire; recorded as
ADR-0022 D-2…D-7.

* **NEA-Q1. Form and place of the decision:** promote this design to an ADR (ADR-0022) with a new
  requirement family (`NEA`), outside the ladder like M7. This plan stays as the long-form plan.
* **NEA-Q2. MPC data terms:** download-only. Each file is pinned by its SHA-256 checksum, never
  committed and never redistributed, and every use credits the IAU Minor Planet Center (NEA-002).
* **Published outputs (D-7, answer "Results yes, data no"):** fitted parameters, uncertainties,
  residual statistics and digests may be published; the observations and per-observation residual
  tables never.
* **NEA-Q3. Which observations:** every observatory, with the X05 observations reported separately
  (NEA-005).
* **NEA-Q4. Radar:** optical only; radar delay and Doppler later.
* **NEA-Q5. Publication intent:** an open, reproducible pipeline and a technical report; a Rubin
  β/γ/J₂ forecast as a separate later study.

## 10. Sources

All retrieved 2026-12-20 for the scoping note; numbers as in that note.

* [9] MPC Observations API: https://docs.minorplanetcenter.net/mpc-ops-docs/apis/get-obs
* [10] MPC FAQ: https://docs.minorplanetcenter.net/mpc-ops-docs/faqs/
* [11] Asteroid Institute Rubin X05 downloads: https://b612.ai/rubin-mpc-downloads/ (file:
  https://storage.googleapis.com/asteroid-institute-public/production/rubin/mpc/obs_sbn/full/csv/obs_sbn_X05_full.csv.gz)
* [14] MPC citation guidance (as quoted): https://dc.zah.uni-heidelberg.de/mpc/q/pla/howtocite
* [16] SITCOMTN-180: https://sitcomtn-180.lsst.io/
* [19] Bernstein, Najafi & Gomes 2025, arXiv:2504.01184
* [20] Verma, Margot & Greenberg 2017, ApJ, doi:10.3847/1538-4357/aa8308, arXiv:1707.08675
* [21] Hees et al. 2015, arXiv:1509.06868
* [22] Greenberg et al. 2020, AJ 159, 92, arXiv:1708.05513
* [23] Fenucci et al. 2023, arXiv:2311.10175
* [24] Dziadura et al. 2025, A&A 693, A31, arXiv:2411.09750
* [27] Farnocchia et al. 2015, arXiv:1407.8317
* [28] Vereš et al. 2017, Icarus 296, 139, doi:10.1016/j.icarus.2017.05.021, arXiv:1703.03479
* Carpino, Milani & Chesley 2003, Icarus 166, 248 (outlier rejection; not in the scoping note, to
  be retrieved before B5)
