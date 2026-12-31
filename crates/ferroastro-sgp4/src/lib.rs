// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Clean-room near-Earth SGP4: a two-line element set in, TEME position and velocity out
//! (CLK-007; ADR-0023 §2 and its amendments of 2026-12-28 and 2026-12-30).
//!
//! # Sources and clean room
//!
//! The equations are those of F. R. Hoots and R. L. Roehrich, *Spacetrack Report No. 3: Models
//! for Propagation of NORAD Element Sets* (1980), Section 6, mathematics only
//! (<https://celestrak.org/NORAD/documentation/spacetrk.pdf>, SHA-256
//! `0ac48df7724b857c14431764a7baa0bf9aa64e570e3941b7244a15cdaea708bd`; founder decision
//! 2026-12-29, "Spacetrack Report #3, maths only (Recommended)"). The constants, TLE format,
//! output frame and verification cases are those of D. A. Vallado, P. Crawford, R. Hujsak and
//! T. S. Kelso, "Revisiting Spacetrack Report #3: Rev 3", AIAA 2006-6753-Rev3
//! (<https://celestrak.org/publications/AIAA/2006-6753/>), pages 1–33 and Appendices D and E.
//!
//! **The coder of this crate worked only from a transcribed specification of those two texts and
//! from the registered verification vectors** (`tests/vectors/sgp4.toml`,
//! `tests/goldens/sgp4-aiaa2006-*.csv`). The coder did not open either publication, and read no
//! SGP4 implementation in any language (ADR-0023 §2; reading record in
//! `docs/validation/sgp4-reading-note.md`).
//!
//! # Scope (founder decision 2026-12-30, "Phase it: 4 cases first")
//!
//! * Near-Earth branch only: a period `2π/n''₀` of 225 min or more returns
//!   [`Sgp4Error::DeepSpaceUnsupported`] (`FA-E1803`).
//! * Verified against the Appendix E rows of catalogue numbers 5, 6251, 29238 and 88888.
//! * **Not reproduced:** the Appendix E mode's low-eccentricity drag guard, its error and decay
//!   thresholds and error codes, and whatever option 'a' changes. Neither source states them.
//!   The crate applies Spacetrack Report No. 3's equations without those rules, and returns
//!   [`Sgp4Error::Unsettled`] (`FA-E1804`) only where the equations themselves become undefined.
//!   It does **not** detect the regimes those rules govern, and elsewhere returns a state.
//! * Deferred: cases 22312, 28057, 28350, 28872 and 29141 depend on these rules. They are not
//!   refused. Over their Appendix E rows the crate returns today (pinned by the CLK-007 test):
//!   - 22312: states within tolerance for the first 22 rows, then `FA-E1804` at the last printed
//!     row (474.2028672 min), where the mean eccentricity of S-30 has become negative;
//!   - 28057: `Ok` states for all 25 rows, outside tolerance (largest differences 1.45 × 10⁻⁵ km
//!     and 7.9 × 10⁻⁹ km/s);
//!   - 28350: states within tolerance for the first 9 rows (to 960 min), then `FA-E1804` for the
//!     last 4 (from 1080 min), negative mean eccentricity;
//!   - 28872: `FA-E1804` from [`Sgp4::new`] (`η ≥ 1`);
//!   - 29141: `Ok` states for all 22 rows, outside tolerance (30.67 km and 0.037 km/s at 420
//!     min), and an `Ok` state with `|r|` below the Earth's equatorial radius at its requested
//!     stop (440 min; no decay check).
//!
//!   See the `# Warning` on [`Sgp4::propagate`].
//!
//! # FerroAstro choices (founder decision 2026-12-30, "AIAA values, documented (Recommended)")
//!
//! * WGS-72 constants of AIAA Table 2 at full precision, with `XKE` as printed there; `s` and
//!   `(q₀ − s)⁴` from 78 km and 120 km in double precision ([`constants`]).
//! * Kepler: tolerance [`KEPLER_TOLERANCE`] (10⁻¹²), cap [`KEPLER_MAX_ITERATIONS`], every step
//!   bounded by [`KEPLER_MAX_STEP`].
//! * Epoch-year pivot [`tle::EPOCH_YEAR_PIVOT`] (57).
//! * Inclination-180° guard [`INCLINATION_180_GUARD`] = `√ε / 2` = 2⁻²⁷ (≈ 7.45 × 10⁻⁹) on
//!   `1 + cos i₀` in S-35b, derived from a stated criterion: the denominator keeps a relative
//!   rounding error of at most `√ε` (derivation in the constant's documentation). The first
//!   value, 1.5 × 10⁻¹², was chosen from the coder's prior general knowledge and equals the one
//!   commonly cited for the reference SGP4 code; it was replaced by the derived value on founder
//!   decision 2026-12-30 ("Replace with a derived value (Recommended)"). The step bound 0.95 and
//!   the pivot 57 equal that code's values. The step bound has a basis in the sources read (the
//!   "0.9 – 1.0" of AIAA p. 17); the pivot 57 has a rationale (1957, the first year of artificial
//!   satellites), not a source (reading note §9.1).
//! * Not tested by the vectors: a mutation spot-check found that changing the `134/81` term of
//!   S-3, the `221` of D4, the `15C₁⁴` term of S-32, or loosening the Kepler tolerance to 10⁻⁶
//!   stays within tolerance on all four in-scope cases. Nor is a small error in `D₃` (S-20)
//!   detected: only 6251 exercises it, its whole `D₃` contribution is about 4.3 × 10⁻⁶ km, so
//!   the 1 × 10⁻⁶ km budget catches relative errors above roughly 23 % but not, for example,
//!   2.5 % (about 1 × 10⁻⁷ km; pinned by a unit test). These high-order terms rest on the
//!   transcription alone.
//! * Perigee-band boundaries: "between 98 and 156 km" is read as `98 ≤ h < 156`; the regimes join
//!   continuously, so the choice only affects rounding.
#![forbid(unsafe_code)]

pub mod constants;
mod error;
mod propagator;
pub mod tle;

pub use error::Sgp4Error;
pub use propagator::{
    DEEP_SPACE_PERIOD_MIN, INCLINATION_180_GUARD, KEPLER_MAX_ITERATIONS, KEPLER_MAX_STEP,
    KEPLER_TOLERANCE, Sgp4, TemeState,
};
pub use tle::Tle;
