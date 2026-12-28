// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! Nutation, IAU 2000A and IAU 2006/2000A: ports of ERFA 2.0.1 `eraNut00a` (`src/nut00a.c`)
//! and `eraNut06a` (`src/nut06a.c`).
//!
//! [`nut00a`] is the MHB2000 luni-solar and planetary nutation (Mathews, Herring & Buffett 2002,
//! J. Geophys. Res. 107, B4) with the free core nutation omitted, as ERFA codes it: 678
//! luni-solar and 687 planetary terms ([`crate::nut00a_table`], generated from `nut00a.c` by
//! `tools/erfa_nut00a_table.py`), summed in reverse order, with the luni-solar and planetary
//! parts using slightly different Delaunay arguments exactly as in MHB2000. [`nut06a`] applies
//! the adjustments of Wallace & Capitaine (2006, A&A 459, 981), Eqs. 5, that make it consistent
//! with the IAU 2006 precession; it is the nutation of FerroAstro's canonical chain (ADR-0018
//! section 1), and [`nut00a`] is public because ERFA's is.
//!
//! **Time scale.** Both take a two-part **TT** Julian date, as ERFA does. The results are
//! nutation in longitude `Δψ` and in obliquity `Δε`, radians, with respect to the equinox and
//! ecliptic of date ([`nut06a`]: the mean equinox and ecliptic of date of the IAU 2006
//! precession). ERFA's notes give the accuracy of the model against the real Earth: [`nut06a`]
//! delivers a pole accurate to a few tens of µas at current epochs, apart from the free core
//! nutation, which is not modelled (ADR-0018 section 4; it is not a pass criterion here).
//!
//! **Numerics.** At `R = f64` both routines perform ERFA's operations in ERFA's order, with C
//! `fmod` and the platform `sin` and `cos` (PARITY-CONTRACT.md, acceptable difference 4). The
//! series coefficients, the MHB2000 argument polynomials and the P03 adjustment factors are model
//! values and stay binary64 literals in every backend (PORTING.md, divergence 2). The unit
//! conversion 0.1 µas → rad is `DAS2R / 1e7`, which in double-double is π/(648 000 · 10⁷) to
//! 106 bits; the angle reductions use 2π to the backend's precision, as for `anp`.
//! Double-double therefore gives the sum of the 1 365 terms without binary64 round-off, not a
//! more accurate Earth.

use crate::dtdb::fmod;
use crate::fundargs::{
    fae03, faf03, faju03, fal03, fama03, fame03, faom03, fapa03, fasa03, faur03, fave03,
};
use crate::nut00a_table::{XLS, XPL};
use crate::precession::{centuries, das2r, horner};
use ferroastro_real::Real;

/// Arcseconds in a full circle (`ERFA_TURNAS`), exact in binary64.
const TURNAS: f64 = 1_296_000.0;

/// Nutation angles `Δψ` (longitude) and `Δε` (obliquity), radians, as returned by ERFA's
/// `eraNut00a` and `eraNut06a` through their `dpsi` and `deps` pointers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nutation<R: Real = f64> {
    /// `Δψ`: nutation in longitude, radians.
    pub dpsi: R,
    /// `Δε`: nutation in obliquity, radians.
    pub deps: R,
}

/// 0.1 microarcsecond in radians (`U2R = ERFA_DAS2R / 1e7` in `nut00a.c`).
fn u2r<R: Real>() -> R {
    das2r::<R>() / R::from_f64(1e7)
}

/// Nutation, IAU 2000A model (ERFA `eraNut00a`): MHB2000 luni-solar and planetary nutation with
/// the free core nutation omitted, at the TT date `date1 + date2` (any split). The obliquity at
/// J2000.0 is assumed to be the Lieske et al. (1977) value of 84 381.448″, as in ERFA.
#[must_use]
pub fn nut00a<R: Real>(date1: R, date2: R) -> Nutation<R> {
    // Interval between fundamental date J2000.0 and given date (JC).
    let t = centuries(date1, date2);

    let ls = luni_solar(t);
    let pl = planetary(t);

    // Add the luni-solar and planetary components.
    Nutation {
        dpsi: ls.dpsi + pl.dpsi,
        deps: ls.deps + pl.deps,
    }
}

/// The luni-solar part of [`nut00a`] at `t` TT Julian centuries since J2000.0, radians
/// (`dpsils`, `depsls` in `nut00a.c`).
fn luni_solar<R: Real>(t: R) -> Nutation<R> {
    // ---- Luni-solar nutation ----
    // Mean anomaly of the Moon (IERS 2003).
    let el = fal03(t);
    // Mean anomaly of the Sun (MHB2000).
    let elp = fmod(
        horner(
            &[
                1_287_104.793_05,
                129_596_581.048_1,
                -0.553_2,
                0.000_136,
                -0.000_011_49,
            ],
            t,
        ),
        R::from_f64(TURNAS),
    ) * das2r();
    // Mean longitude of the Moon minus that of the ascending node (IERS 2003).
    let f = faf03(t);
    // Mean elongation of the Moon from the Sun (MHB2000).
    let d = fmod(
        horner(
            &[
                1_072_260.703_69,
                1_602_961_601.209_0,
                -6.370_6,
                0.006_593,
                -0.000_031_69,
            ],
            t,
        ),
        R::from_f64(TURNAS),
    ) * das2r();
    // Mean longitude of the ascending node of the Moon (IERS 2003).
    let om = faom03(t);

    // Summation of the luni-solar series (in reverse order).
    let (mut dp, mut de) = (R::ZERO, R::ZERO);
    for &(n, c) in XLS.iter().rev() {
        let [nl, nlp, nf, nd, nom] = n.map(|x| R::from_i32(i32::from(x)));
        let [sp, spt, cp, ce, cet, se] = c.map(R::from_f64);
        // Argument and functions.
        let arg = fmod(nl * el + nlp * elp + nf * f + nd * d + nom * om, R::TAU);
        let (sarg, carg) = (arg.sin(), arg.cos());
        // Term.
        dp += (sp + spt * t) * sarg + cp * carg;
        de += (ce + cet * t) * carg + se * sarg;
    }
    // Convert from 0.1 microarcsec units to radians.
    Nutation {
        dpsi: dp * u2r::<R>(),
        deps: de * u2r::<R>(),
    }
}

/// The planetary part of [`nut00a`] at `t` TT Julian centuries since J2000.0, radians
/// (`dpsipl`, `depspl` in `nut00a.c`).
fn planetary<R: Real>(t: R) -> Nutation<R> {
    // ---- Planetary nutation ----
    // MHB2000 uses slightly different Delaunay arguments here; ERFA reproduces this faithfully.
    // Mean anomaly of the Moon (MHB2000).
    let al = fmod(
        R::from_f64(2.355_555_98) + R::from_f64(8_328.691_426_955_4) * t,
        R::TAU,
    );
    // Mean longitude of the Moon minus that of the ascending node (MHB2000).
    let af = fmod(
        R::from_f64(1.627_905_234) + R::from_f64(8_433.466_158_131) * t,
        R::TAU,
    );
    // Mean elongation of the Moon from the Sun (MHB2000).
    let ad = fmod(
        R::from_f64(5.198_466_741) + R::from_f64(7_771.377_146_812_1) * t,
        R::TAU,
    );
    // Mean longitude of the ascending node of the Moon (MHB2000).
    let aom = fmod(
        R::from_f64(2.182_439_20) - R::from_f64(33.757_045) * t,
        R::TAU,
    );
    // General accumulated precession in longitude (IERS 2003).
    let apa = fapa03(t);
    // Planetary longitudes, Mercury through Uranus (IERS 2003).
    let alme = fame03(t);
    let alve = fave03(t);
    let alea = fae03(t);
    let alma = fama03(t);
    let alju = faju03(t);
    let alsa = fasa03(t);
    let alur = faur03(t);
    // Neptune longitude (MHB2000).
    let alne = fmod(
        R::from_f64(5.321_159_000) + R::from_f64(3.812_777_400_0) * t,
        R::TAU,
    );

    // Summation of the planetary series (in reverse order).
    let (mut dp, mut de) = (R::ZERO, R::ZERO);
    for &(n, c) in XPL.iter().rev() {
        let [nl, nf, nd, nom, nme, nve, nea, nma, nju, nsa, nur, nne, npa] =
            n.map(|x| R::from_i32(i32::from(x)));
        let [sp, cp, se, ce] = c.map(|x| R::from_i32(i32::from(x)));
        // Argument and functions (ERFA's sum, left to right).
        let arg = fmod(
            nl * al
                + nf * af
                + nd * ad
                + nom * aom
                + nme * alme
                + nve * alve
                + nea * alea
                + nma * alma
                + nju * alju
                + nsa * alsa
                + nur * alur
                + nne * alne
                + npa * apa,
            R::TAU,
        );
        let (sarg, carg) = (arg.sin(), arg.cos());
        // Term.
        dp += sp * sarg + cp * carg;
        de += se * sarg + ce * carg;
    }
    // Convert from 0.1 microarcsec units to radians.
    Nutation {
        dpsi: dp * u2r::<R>(),
        deps: de * u2r::<R>(),
    }
}

/// IAU 2000A nutation with the adjustments that match the IAU 2006 precession (ERFA
/// `eraNut06a`), at the TT date `date1 + date2`: the P03 adjustments of Wallace & Capitaine
/// (2006), Eqs. 5, for the change from the IAU 1980 to the IAU 2006 obliquity and for the
/// secular variation of the dynamical form factor J2.
#[must_use]
pub fn nut06a<R: Real>(date1: R, date2: R) -> Nutation<R> {
    // Interval between fundamental date J2000.0 and given date (JC).
    let t = centuries(date1, date2);

    // Factor correcting for secular variation of J2.
    let fj2 = R::from_f64(-2.777_4e-6) * t;

    // Obtain IAU 2000A nutation.
    let Nutation { dpsi: dp, deps: de } = nut00a(date1, date2);

    // Apply P03 adjustments (Wallace & Capitaine, 2006, Eqs. 5).
    Nutation {
        dpsi: dp + dp * (R::from_f64(0.469_7e-6) + fj2),
        deps: de + de * fj2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nut00a_table::{XLS_FNV1A64, XPL_FNV1A64};

    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325; // lint: allow-literal(FNV-1a 64 offset basis, not a physical value)
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3; // lint: allow-literal(FNV-1a 64 prime, not a physical value)

    /// FNV-1a 64 over a sequence of 8-byte little-endian words.
    fn fnv1a64(words: impl Iterator<Item = u64>) -> u64 {
        words.flat_map(u64::to_le_bytes).fold(FNV_OFFSET, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(FNV_PRIME)
        })
    }

    /// The two's-complement bits of an integer as a little-endian `i64` word.
    fn word(x: i64) -> u64 {
        u64::from_le_bytes(x.to_le_bytes())
    }

    /// Table integrity (ADR-0018 section 2, "Series tables"): the generated tables have ERFA's
    /// row counts (678 luni-solar, 687 planetary; `NLS` and `NPL` in `nut00a.c`), and the
    /// compiled values hash to the FNV-1a checksums the generator computed from the C literals.
    /// A literal that Rust reads as a different binary64, a dropped or reordered row, or a
    /// swapped column fails here.
    /// Verifies: PHY-024, DEP-009
    #[test]
    fn nut00a_tables_match_the_generator_checksums() {
        assert_eq!(XLS.len(), 678, "ERFA nut00a.c NLS");
        assert_eq!(XPL.len(), 687, "ERFA nut00a.c NPL");
        let xls = XLS.iter().flat_map(|(n, c)| {
            n.iter()
                .map(|&m| word(i64::from(m)))
                .chain(c.iter().map(|x| x.to_bits()))
        });
        let xpl = XPL.iter().flat_map(|(n, c)| {
            n.iter()
                .map(|&m| word(i64::from(m)))
                .chain(c.iter().map(|&x| word(i64::from(x))))
        });
        assert_eq!(fnv1a64(xls), XLS_FNV1A64, "xls checksum");
        assert_eq!(fnv1a64(xpl), XPL_FNV1A64, "xpl checksum");
    }

    /// Structural checks on the series that do not depend on the generator: the first
    /// luni-solar row is the 18.6-year term in `Ω` alone, and the planetary multiplier of the
    /// general precession is in ERFA's range 0..=2.
    /// Verifies: PHY-024
    #[test]
    fn nut00a_tables_have_erfa_layout() {
        assert_eq!(XLS.first().map(|r| r.0), Some([0, 0, 0, 0, 1]));
        assert!(XPL.iter().all(|(n, _)| (0..=2).contains(&n[12])));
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
