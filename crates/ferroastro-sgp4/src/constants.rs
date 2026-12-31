// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! WGS-72 constants of option '72' (Vallado et al. 2006, Table 2, p. 15) and the SGP4 constants
//! derived from them (Hoots and Roehrich 1980, Section 12, pp. 76–78).
//!
//! Founder decision 2026-12-30, "AIAA values, documented (Recommended)": the full-precision
//! Table 2 values are used, with `XKE` as Table 2 prints it (not the STR#3 value 0.0743669161),
//! and `s` and `(q₀ − s)⁴` are formed in double precision from the 78 km and 120 km heights that
//! the printed STR#3 values encode, instead of the printed 9-digit values.

/// Earth's gravitational parameter μ, km³/s² (Table 2). Recorded; the propagator uses [`XKE`].
pub const MU_KM3_S2: f64 = 398_600.8;
/// Earth's equatorial radius `R_K` = XKMPER, km per Earth radius (Table 2; STR#3 p. 76).
pub const XKMPER_KM: f64 = 6378.135;
/// Second zonal harmonic `J₂` (Table 2).
pub const J2: f64 = 0.001_082_616;
/// Third zonal harmonic `J₃` (Table 2).
pub const J3: f64 = -0.000_002_538_81;
/// Fourth zonal harmonic `J₄` (Table 2).
pub const J4: f64 = -0.000_001_655_97;
/// `k_e = 60/√(R_K³/μ)` in (er)^{3/2}/min, as Table 2 prints it.
pub const XKE: f64 = 0.074_366_916_133_17;
/// Earth radius in distance units, `a_E` (STR#3 p. 77).
pub const AE: f64 = 1.0;
/// `k₂ = ½ J₂ a_E²` (STR#3 p. 76).
pub const K2: f64 = 0.5 * J2 * AE * AE;
/// `k₄ = −⅜ J₄ a_E⁴` (STR#3 p. 76).
pub const K4: f64 = -0.375 * J4 * AE * AE * AE * AE;
/// `A₃,₀ = −J₃ a_E³` (STR#3 p. 78).
pub const A30: f64 = -J3 * AE * AE * AE;
/// Height of the density-function parameter `s` above the surface, km (STR#3 `S` = 1.01222928 er
/// = `a_E` + 78 km to its printed digits; sgp4-spec §14.2).
pub const S_HEIGHT_KM: f64 = 78.0;
/// Height of `q₀` above the surface, km (STR#3 `QOMS2T` = `((q₀ − s))⁴` with `q₀ − s` = 42 km).
pub const Q0_HEIGHT_KM: f64 = 120.0;
/// Minutes per day (STR#3 `XMNPDA`).
pub const MINUTES_PER_DAY: f64 = 1440.0;

/// `s` in Earth radii: `a_E + 78 km / XKMPER`.
#[must_use]
pub fn s_er() -> f64 {
    AE + S_HEIGHT_KM / XKMPER_KM
}

/// `(q₀ − s)⁴` in (er)⁴: `((120 km − 78 km)/XKMPER)⁴`.
#[must_use]
pub fn qoms2t_er4() -> f64 {
    let q = (Q0_HEIGHT_KM - S_HEIGHT_KM) / XKMPER_KM;
    q * q * q * q
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Table 2's XKE agrees with its own formula `60/√(R_K³/μ)`, and the derived `s` and
    /// `QOMS2T` round to the 9-digit STR#3 values.
    #[test]
    fn derived_constants_are_consistent() {
        let xke = 60.0 / (XKMPER_KM.powi(3) / MU_KM3_S2).sqrt(); // lint: allow-literal(formula and printed STR#3 digits under test, not an oracle)
        assert!((xke - XKE).abs() < 1e-14, "{xke}"); // lint: allow-literal(formula and printed STR#3 digits under test, not an oracle)
        assert!((s_er() - 1.012_229_28).abs() < 5e-9); // lint: allow-literal(formula and printed STR#3 digits under test, not an oracle)
        assert!((qoms2t_er4() - 1.880_279_16e-9).abs() < 5e-17); // lint: allow-literal(formula and printed STR#3 digits under test, not an oracle)
    }
}
