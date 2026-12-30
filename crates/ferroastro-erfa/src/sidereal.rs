// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! Earth rotation angle and Greenwich sidereal time: ports of ERFA 2.0.1 `eraEra00`
//! (`src/era00.c`), `eraGmst06` (`src/gmst06.c`), `eraGmst82` (`src/gmst82.c`), `eraGst06`
//! (`src/gst06.c`), `eraGst06a` (`src/gst06a.c`) and `eraEe06a` (`src/ee06a.c`).
//!
//! The Earth rotation angle is the IAU 2000 expression of Capitaine, Guinot & `McCarthy` 2000
//! (A&A 355, 398), Expression 22, with the time argument in days and the integer part of the
//! `1.002 737 811 911 354 48` rate removed, as ERFA codes it (IERS Conventions 2003, chapter 5,
//! Eq. 14). The GMST is that of Capitaine, Wallace & Chapront 2005 (A&A 432, 355), consistent
//! with the IAU 2006 precession only. [`gmst82`] is the IAU 1982 expression (Aoki et al. 1982,
//! A&A 105, 359; Transactions of the IAU XVIII B, 67, 1983). It is outside ADR-0018's IAU 2006
//! scope and is ported for one use: the TEME frame of SGP4 output, which AIAA 2006-6753 defines
//! through GMST 1982 (ADR-0023 section 2, CLK-005). It must not stand in for [`gmst06`].
//!
//! [`gst06a`] is the Greenwich apparent sidereal time of Wallace & Capitaine (2006, A&A 459,
//! 981), formed CIO-based as ERA minus the equation of the origins; [`ee06a`] is GAST − GMST.
//!
//! **Time scales.** [`era00`] and [`gmst82`] take a two-part **UT1** Julian date. [`gmst06`],
//! [`gst06`] and [`gst06a`] take UT1 (for the Earth rotation) and **TT** (for the precession
//! and nutation), as ERFA does; using UT1 for both causes errors of order 100 µas (ERFA's
//! note). [`ee06a`] takes TT only. These are the raw ERFA-shaped functions: the typed
//! `Epoch<Ut1>` API is built on them in `ferroastro-frames` once UT1 is obtainable from an EOP
//! record (ADR-0018 section 5, PHY-025).
//!
//! **Numerics.** At `R = f64` every routine performs ERFA's operations in ERFA's order, so the
//! results are ERFA's up to the `libm` crate's `sin`, `cos` and `atan2` that [`gst06`] reaches through
//! the nutation, s and the equation of the origins. In double-double the two ERA constants `0.779 057 273 264 0` and
//! `0.002 737 811 911 354 48`, which the IAU defines as decimals, are exact to 106 bits
//! (PARITY-CONTRACT.md, acceptable difference 3); the GMST polynomial coefficients are model
//! values and stay binary64 literals in every backend (PORTING.md, divergence 2), as do the
//! IAU 1982 coefficients of [`gmst82`]; its seconds-to-radians factor 2π/86400 is exact to the
//! backend's precision (`ERFA_DS2R` bit for bit in `f64`).

use crate::cio::{eors, s06};
use crate::consts::{DAYSEC, DJ00, DJC};
use crate::dtdb::fmod;
use crate::npb::{bpn2xy, pnm06a};
use crate::precession::{centuries, das2r, horner};
use crate::vecmat::{Matrix3, anp, anpm};
use ferroastro_real::Real;

/// ERA at J2000.0 UT1, in revolutions (`0.7790572732640` in ERFA), exact to 106 bits in
/// double-double. The low word is the decimal remainder, computed with Python's `decimal` at
/// 60 digits.
fn era_at_j2000<R: Real>() -> R {
    R::from_parts(0.779_057_273_264_0, 1.688_498_650_764_813_6e-17)
}

/// ERA rate minus one revolution per UT1 day, in revolutions per day (`0.00273781191135448` in
/// ERFA), exact to 106 bits in double-double (low word as for [`era_at_j2000`]).
fn era_rate_excess<R: Real>() -> R {
    R::from_parts(0.002_737_811_911_354_48, 1.196_960_640_430_688_6e-19)
}

/// Earth rotation angle, IAU 2000 model (ERFA `eraEra00`), radians in `0 ≤ θ < 2π`, at the UT1
/// date `dj1 + dj2` (any split; precision is best with `dj1` at 0 h UT1 and `dj2` the
/// fraction of the day, or the reverse).
#[must_use]
pub fn era00<R: Real>(dj1: R, dj2: R) -> R {
    // Days since fundamental epoch (ERFA orders the parts by value, not by magnitude).
    let (d1, d2) = if dj1 < dj2 { (dj1, dj2) } else { (dj2, dj1) };
    let t = d1 + (d2 - R::from_f64(DJ00));

    // Fractional part of T (days).
    let f = fmod(d1, R::ONE) + fmod(d2, R::ONE);

    // Earth rotation angle at this UT1.
    anp(R::TAU * (f + era_at_j2000::<R>() + era_rate_excess::<R>() * t))
}

/// Greenwich mean sidereal time consistent with the IAU 2006 precession (ERFA `eraGmst06`),
/// radians in `0 ≤ GMST < 2π`, from the UT1 date `uta + utb` and the TT date `tta + ttb`.
#[must_use]
pub fn gmst06<R: Real>(uta: R, utb: R, tta: R, ttb: R) -> R {
    // TT Julian centuries since J2000.0.
    let t = centuries(tta, ttb);

    // Greenwich mean sidereal time, IAU 2006 (polynomial in arcseconds).
    anp(era00(uta, utb)
        + horner(
            &[
                0.014_506,
                4_612.156_534,
                1.391_581_7,
                -0.000_000_44,
                -0.000_029_956,
                -0.000_000_036_8,
            ],
            t,
        ) * das2r())
}

/// Seconds of time to radians (`ERFA_DS2R` in `f64`; 2π/86400 to the backend's precision).
fn ds2r<R: Real>() -> R {
    R::TAU / R::from_f64(DAYSEC)
}

/// Greenwich mean sidereal time, IAU 1982 model (ERFA `eraGmst82`), radians in `0 ≤ GMST < 2π`,
/// at the UT1 date `dj1 + dj2` (any split; precision is best with `dj1` at 0 h UT1 and `dj2` the
/// fraction of the day, or the reverse).
///
/// The IAU 1982 polynomial gives GMST − UT1 in seconds of time; ERFA moves its constant term by
/// 12 h for the noon phasing of the Julian date and adds the fraction of the UT1 day, so whole
/// days drop out. Use it for TEME (AIAA 2006-6753), not with the IAU 2006 precession.
#[must_use]
pub fn gmst82<R: Real>(dj1: R, dj2: R) -> R {
    // Coefficients of the IAU 1982 GMST-UT1 model, in seconds of time; A is moved by 12 hours
    // because the UT1 Julian date begins at noon.
    let a = R::from_f64(24_110.548_41) - R::from_f64(DAYSEC) / R::from_f64(2.0);
    let b = R::from_f64(8_640_184.812_866);
    let c = R::from_f64(0.093_104);
    let d = R::from_f64(-6.2e-6);

    // Julian centuries since the fundamental epoch (ERFA orders the parts by value).
    let (d1, d2) = if dj1 < dj2 { (dj1, dj2) } else { (dj2, dj1) };
    let t = (d1 + (d2 - R::from_f64(DJ00))) / R::from_f64(DJC);

    // Fractional part of JD(UT1), in seconds.
    let f = R::from_f64(DAYSEC) * (fmod(d1, R::ONE) + fmod(d2, R::ONE));

    // GMST at this UT1.
    anp(ds2r::<R>() * ((a + (b + (c + d * t) * t) * t) + f))
}

/// Greenwich apparent sidereal time, IAU 2006, given the NPB matrix (ERFA `eraGst06`), radians
/// in `0 ≤ GAST < 2π`, from the UT1 date `uta + utb`, the TT date `tta + ttb` and the classical
/// nutation × precession × bias matrix `rnpb`: `anp(ERA − EO)`, with EO from [`eors`] and
/// [`s06`] at the CIP X, Y of `rnpb`. Apart from the IAU 2006 series for s + XY/2 it is
/// independent of the precession-nutation model, so any equinox-based NPB matrix may be used.
#[must_use]
pub fn gst06<R: Real>(uta: R, utb: R, tta: R, ttb: R, rnpb: &Matrix3<R>) -> R {
    // Extract CIP coordinates.
    let (x, y) = bpn2xy(rnpb);

    // The CIO locator, s.
    let s = s06(tta, ttb, x, y);

    // Greenwich apparent sidereal time.
    let era = era00(uta, utb);
    let eors = eors(rnpb, s);
    anp(era - eors)
}

/// Greenwich apparent sidereal time, IAU 2006 precession and IAU 2000A nutation (ERFA
/// `eraGst06a`), radians in `0 ≤ GAST < 2π`, from the UT1 date `uta + utb` and the TT date
/// `tta + ttb`: [`gst06`] with the matrix of [`pnm06a`].
#[must_use]
pub fn gst06a<R: Real>(uta: R, utb: R, tta: R, ttb: R) -> R {
    // Classical nutation x precession x bias matrix, IAU 2000A.
    let rnpb = pnm06a(tta, ttb);

    // Greenwich apparent sidereal time.
    gst06(uta, utb, tta, ttb, &rnpb)
}

/// Equation of the equinoxes, IAU 2006/2000A (ERFA `eraEe06a`), radians in `±π`, at the TT
/// date `date1 + date2`: `anpm(gst06a − gmst06)`, both evaluated with UT1 = 0, as ERFA does
/// (the UT1 parts cancel). GAST = GMST + equation of the equinoxes.
#[must_use]
pub fn ee06a<R: Real>(date1: R, date2: R) -> R {
    // Apparent and mean sidereal times.
    let gst06a = gst06a(R::ZERO, R::ZERO, date1, date2);
    let gmst06 = gmst06(R::ZERO, R::ZERO, date1, date2);

    // Equation of the equinoxes.
    anpm(gst06a - gmst06)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferroastro_real::DoubleDouble;

    /// `(c · 10^k − numerator) / numerator` in double-double. Derivation: the decimal is exactly
    /// `numerator / 10^k`; both integers are exact in binary64 (the numerators are below 2^53,
    /// and 10^k = 2^k · 5^k with 5^17 < 2^53), so the only error is the double-double product
    /// and division, about 2^-104 relative.
    fn rel_residual(c: DoubleDouble, numerator: f64, pow10: f64) -> f64 {
        let n = DoubleDouble::from_f64(numerator);
        ((c * DoubleDouble::from_f64(pow10) - n) / n).abs().to_f64()
    }

    /// The double-double ERA constants are the IAU 2000 decimals to about 1e-30 relative, and
    /// the f64 ones are ERFA's binary64 literals (ADR-0018 section 4, PARITY-CONTRACT.md
    /// acceptable difference 3). Without the low words the residuals would be about 2e-17 and
    /// 4e-17.
    /// Verifies: PHY-025, DEP-009
    #[test]
    fn era_constants_are_exact_decimals_in_double_double() {
        // 0.7790572732640 = 7790572732640 / 10^13 (IAU 2000 ERA at J2000.0, in revolutions).
        const ERA0_NUM: f64 = 7_790_572_732_640.0; // lint: allow-literal(IAU 2000 defining decimal of era00, the constant under test)
        const ERA0_POW10: f64 = 1e13; // lint: allow-literal(denominator of that decimal)
        // 0.00273781191135448 = 273781191135448 / 10^17 (rate in excess of 1 rev per UT1 day).
        const RATE_NUM: f64 = 273_781_191_135_448.0; // lint: allow-literal(IAU 2000 defining decimal of era00, the constant under test)
        const RATE_POW10: f64 = 1e17; // lint: allow-literal(denominator of that decimal)
        // The binary64 literals of ERFA's era00.c.
        const ERA0_F64: f64 = 0.779_057_273_264_0; // lint: allow-literal(ERFA era00.c literal)
        const RATE_F64: f64 = 0.002_737_811_911_354_48; // lint: allow-literal(ERFA era00.c literal)
        const EXACT: f64 = 1e-30; // lint: allow-literal(double-double exactness, about 2^-100)

        let era0 = rel_residual(era_at_j2000::<DoubleDouble>(), ERA0_NUM, ERA0_POW10);
        let rate = rel_residual(era_rate_excess::<DoubleDouble>(), RATE_NUM, RATE_POW10);
        assert!(era0 < EXACT, "ERA0 relative residual {era0:e}");
        assert!(rate < EXACT, "rate relative residual {rate:e}");
        assert_eq!(era_at_j2000::<f64>().to_bits(), ERA0_F64.to_bits());
        assert_eq!(era_rate_excess::<f64>().to_bits(), RATE_F64.to_bits());
    }

    /// The `f64` seconds-to-radians factor of `gmst82` is ERFA's `ERFA_DS2R` literal bit for bit,
    /// and the double-double one is 2π/86400 to about 1e-30 relative.
    /// Verifies: CLK-005, DEP-009
    #[test]
    fn ds2r_is_erfa_ds2r_in_f64_and_exact_in_double_double() {
        #[expect(
            clippy::excessive_precision,
            reason = "ERFA_DS2R is written as erfam.h writes it, so the bit comparison checks that text"
        )]
        const ERFA_DS2R: f64 = 7.272_205_216_643_039_903_848_712e-5; // lint: allow-literal(ERFA erfam.h ERFA_DS2R literal)
        const EXACT: f64 = 1e-30; // lint: allow-literal(double-double exactness, about 2^-100)
        assert_eq!(ds2r::<f64>().to_bits(), ERFA_DS2R.to_bits());
        let dd = ds2r::<DoubleDouble>();
        let back = dd * DoubleDouble::from_f64(DAYSEC);
        let rel = ((back - DoubleDouble::TAU) / DoubleDouble::TAU)
            .abs()
            .to_f64();
        assert!(rel < EXACT, "ds2r relative residual {rel:e}");
    }
}

// ERFA licence, retained verbatim (BSD-3-Clause condition 1):
//
// Copyright (C) 2013-2023, NumFOCUS Foundation.
// All rights reserved.
//
// This library is derived, with permission, from the International
// Astronomical Union's "Standards of Fundamental Astronomy" library,
// available from http://www.iausofa.org.
//
// The ERFA version is intended to retain identical functionality to
// the SOFA library, but made distinct through different function and
// file names, as set out in the SOFA license conditions.  The SOFA
// original has a role as a reference standard for the IAU and IERS,
// and consequently redistribution is permitted only in its unaltered
// state.  The ERFA version is not subject to this restriction and
// therefore can be included in distributions which do not support the
// concept of "read only" software.
//
// Although the intent is to replicate the SOFA API (other than
// replacement of prefix names) and results (with the exception of
// bugs;  any that are discovered will be fixed), SOFA is not
// responsible for any errors found in this version of the library.
//
// If you wish to acknowledge the SOFA heritage, please acknowledge
// that you are using a library derived from SOFA, rather than SOFA
// itself.
//
//
// TERMS AND CONDITIONS
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions
// are met:
//
// 1 Redistributions of source code must retain the above copyright
//   notice, this list of conditions and the following disclaimer.
//
// 2 Redistributions in binary form must reproduce the above copyright
//   notice, this list of conditions and the following disclaimer in
//   the documentation and/or other materials provided with the
//   distribution.
//
// 3 Neither the name of the Standards Of Fundamental Astronomy Board,
//   the International Astronomical Union nor the names of its
//   contributors may be used to endorse or promote products derived
//   from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS
// FOR A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE
// COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT,
// INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
// BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
// LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
// CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
// LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN
// ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
// POSSIBILITY OF SUCH DAMAGE.
