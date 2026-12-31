// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! The CIP X, Y and the celestial-to-intermediate matrix, IAU 2006/2000A: ports of ERFA 2.0.1
//! `eraXy06` (`src/xy06.c`), `eraXys06a` (`src/xys06a.c`), `eraC2ixys` (`src/c2ixys.c`) and
//! `eraC2i06a` (`src/c2i06a.c`).
//!
//! [`xy06`] evaluates the CIP X, Y directly from series (Capitaine, Wallace & Chapront 2003,
//! A&A 412, 567; Capitaine & Wallace 2006, A&A 450, 855; IERS Conventions 2003, chapter 5): a
//! degree-5 polynomial and 4 755 amplitudes on 653 luni-solar and 656 planetary frequencies
//! ([`crate::xy06_table`], generated from `xy06.c` by `tools/erfa_xy06_table.py`), walked
//! backwards through the frequencies and their amplitudes, planetary first, as ERFA does. It is
//! the series-based alternative to the angles-based X, Y of [`xys06a`] (from the bottom row of
//! [`pnm06a`], [`bpn2xy`]); ERFA's note 4 says the two agree at the 1 µas level at present, and
//! warns against mixing the two methods in one application. [`c2ixys`] forms the GCRS-to-CIRS
//! matrix from X, Y and s, `R_z(−(E + s)) · R_y(d) · R_z(E)` with `E`, `d` the spherical angles of
//! the CIP (IERS Conventions 2003, chapter 5, equation 10), and [`c2i06a`] is [`c2ixys`] of the
//! angles-based X, Y and [`s06`].
//!
//! **Time scale and frames.** Dates are two-part **TT** Julian dates. X, Y are the GCRS
//! components of the CIP unit vector (radians, dimensionless); the matrices act on column
//! vectors, `V(CIRS) = rc2i · V(GCRS)`, and include frame bias, precession and nutation.
//!
//! **Numerics.** At `R = f64` the routines perform ERFA's operations in ERFA's order, with the
//! `sin`, `cos`, `atan2` and `atan` of the pinned `libm` crate (PARITY-CONTRACT.md, acceptable
//! difference 4). The series coefficients stay binary64 literals in every backend (PORTING.md,
//! divergence 2); the arcsecond-to-radian factor is π/648000 to the backend's precision. As in
//! `s06.c`, ERFA does not reduce the [`xy06`] arguments modulo 2π, and neither does the port; it
//! skips zero multipliers when it forms an argument, and so does the port.

use crate::cio::s06;
use crate::fundargs::{
    fad03, fae03, faf03, faju03, fal03, falp03, fama03, fame03, fane03, faom03, fapa03, fasa03,
    faur03, fave03,
};
use crate::npb::{bpn2xy, pnm06a};
use crate::precession::{centuries, das2r};
use crate::vecmat::{Matrix3, ir, ry, rz};
use crate::xy06_table::{A, JAPT, JASC, JAXY, MFALS, MFAPL, NC, XYP};
use ferroastro_real::Real;

/// Maximum power of T in the polynomials for X and Y (`MAXPT` in `xy06.c`).
const MAXPT: usize = 5;

/// Accumulate onto `xy` the terms of the frequencies whose multiplier rows are `mult` and whose
/// amplitude pointers are `nc` (the matching block of [`NC`]), walking the frequencies and, within
/// each, its amplitudes backwards, as ERFA does. `ialast` is ERFA's 1-based index of the last
/// amplitude still to be used; the function returns the next `ialast`. A multiplier row applies
/// to the first `N` fundamental arguments.
fn amplitudes<R: Real, const N: usize>(
    xy: &mut [R; 2],
    mut ialast: usize,
    mult: &[[i8; N]],
    nc: &[u16],
    fa: &[R; 14],
    pt: &[R; MAXPT + 1],
) -> usize {
    for (row, &first) in mult.iter().zip(nc.iter()).rev() {
        // Obtain the argument functions.
        let mut arg = R::ZERO;
        for (&m, &f) in row.iter().zip(fa.iter()) {
            if m != 0 {
                arg += R::from_i32(i32::from(m)) * f;
            }
        }
        let (sin, cos) = (arg.sin(), arg.cos());

        // Work backwards through the amplitudes at this frequency: ERFA's a[ia-1] … a[ialast-1].
        // The pointers start at 1 and never decrease, and every frequency has at most 20
        // amplitudes (the generator and `xy06_tables_have_erfa_layout` check both), so the
        // slice exists and pairs each amplitude with its usage entry; the fallbacks below are
        // unreachable.
        let ia = usize::from(first);
        let amps = A.get(ia.saturating_sub(1)..ialast).unwrap_or(&[]);
        let usage = JAXY.iter().zip(JASC.iter()).zip(JAPT.iter());
        for (&a, ((&jxy, &jsc), &jpt)) in amps.iter().zip(usage).rev() {
            let Some(&p) = pt.get(usize::from(jpt)) else {
                continue;
            };
            // Sin or cos; X or Y; accumulate the component.
            let sc = if jsc == 0 { sin } else { cos };
            let term = R::from_f64(a) * sc * p;
            if jxy == 0 {
                xy[0] += term;
            } else {
                xy[1] += term;
            }
        }
        ialast = ia.saturating_sub(1);
    }
    ialast
}

/// X, Y coordinates of the Celestial Intermediate Pole from series based on IAU 2006 precession
/// and IAU 2000A nutation (ERFA `eraXy06`), radians, at the TT date `date1 + date2`. They are
/// the GCRS components of the CIP unit vector and include frame bias, precession and nutation.
/// Returns `(x, y)`.
#[must_use]
pub fn xy06<R: Real>(date1: R, date2: R) -> (R, R) {
    // Interval between fundamental date J2000.0 and given date (JC).
    let t = centuries(date1, date2);

    // Powers of T.
    let mut pt = [R::ZERO; MAXPT + 1];
    let mut w = R::ONE;
    for p in &mut pt {
        *p = w;
        w *= t;
    }

    // Initialize totals in X and Y: polynomial, luni-solar, planetary.
    let mut xypr = [R::ZERO; 2];
    let mut xyls = [R::ZERO; 2];
    let mut xypl = [R::ZERO; 2];

    // Fundamental arguments (IERS 2003): l, l', F, D, Ω, Mercury … Neptune, p_A.
    let fa = [
        fal03(t),
        falp03(t),
        faf03(t),
        fad03(t),
        faom03(t),
        fame03(t),
        fave03(t),
        fae03(t),
        fama03(t),
        faju03(t),
        fasa03(t),
        faur03(t),
        fane03(t),
        fapa03(t),
    ];

    // Polynomial part of precession-nutation.
    for (total, coefficients) in xypr.iter_mut().zip(XYP.iter()) {
        for (&c, &p) in coefficients.iter().zip(pt.iter()).rev() {
            *total += R::from_f64(c) * p;
        }
    }

    // Nutation periodic terms, planetary, then luni-solar: work backwards through the
    // coefficients per frequency list. `NC` holds the luni-solar pointers first (an exact
    // split: `NC` has `NFLS + NFPL` entries, checked by the generator; the fallback is
    // unreachable).
    let (nc_ls, nc_pl) = NC.split_at_checked(MFALS.len()).unwrap_or((&[], &[]));
    let ialast = amplitudes(&mut xypl, A.len(), &MFAPL, nc_pl, &fa, &pt);
    // Continue working backwards through the number of coefficients list.
    amplitudes(&mut xyls, ialast, &MFALS, nc_ls, &fa, &pt);

    // Results: CIP unit vector components.
    let u = R::from_f64(1e6);
    let x = das2r::<R>() * (xypr[0] + (xyls[0] + xypl[0]) / u);
    let y = das2r::<R>() * (xypr[1] + (xyls[1] + xypl[1]) / u);
    (x, y)
}

/// The CIP X, Y and the CIO locator s, IAU 2006/2000A (ERFA `eraXys06a`), radians, at the TT
/// date `date1 + date2`: X, Y from the bottom row of [`pnm06a`] ([`bpn2xy`]), not from the
/// series of [`xy06`], and s from [`s06`] at that X, Y. Returns `(x, y, s)`.
#[must_use]
pub fn xys06a<R: Real>(date1: R, date2: R) -> (R, R, R) {
    // Form the bias-precession-nutation matrix, IAU 2006/2000A.
    let rbpn = pnm06a(date1, date2);
    // Extract X,Y.
    let (x, y) = bpn2xy(&rbpn);
    // Obtain s.
    let s = s06(date1, date2, x, y);
    (x, y, s)
}

/// Form the celestial-to-intermediate matrix, GCRS to CIRS, given the CIP X, Y and the CIO
/// locator s (ERFA `eraC2ixys`), all radians: `V(CIRS) = rc2i · V(GCRS)`. Its bottom row is the
/// CIP unit vector `(x, y, √(1 − x² − y²))` in the GCRS.
#[must_use]
pub fn c2ixys<R: Real>(x: R, y: R, s: R) -> Matrix3<R> {
    // Obtain the spherical angles E and d.
    let r2 = x * x + y * y;
    let e = if r2 > R::ZERO { y.atan2(x) } else { R::ZERO };
    let d = (r2 / (R::ONE - r2)).sqrt().atan();

    // Form the matrix.
    let rc2i = ir();
    let rc2i = rz(e, rc2i);
    let rc2i = ry(d, rc2i);
    rz(-(e + s), rc2i)
}

/// Form the celestial-to-intermediate matrix, GCRS to CIRS, for a TT date, IAU 2006 precession
/// and IAU 2000A nutation (ERFA `eraC2i06a`): [`c2ixys`] of the X, Y of [`pnm06a`] and the
/// [`s06`] at them. The celestial pole offsets dX, dY are not applied; to include them, call
/// [`c2ixys`] with the corrected X, Y.
#[must_use]
pub fn c2i06a<R: Real>(date1: R, date2: R) -> Matrix3<R> {
    // Obtain the celestial-to-true matrix (IAU 2006/2000A).
    let rbpn = pnm06a(date1, date2);
    // Extract the X,Y coordinates.
    let (x, y) = bpn2xy(&rbpn);
    // Obtain the CIO locator.
    let s = s06(date1, date2, x, y);
    // Form the celestial-to-intermediate matrix.
    c2ixys(x, y, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xy06_table::XY06_FNV1A64;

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
    /// lengths (`xyp` 2 × 6; `NFLS` = 653 and `NFPL` = 656 frequencies, one `nc` pointer each;
    /// `NA` = 4 755 amplitudes; 20 usage entries), and the compiled values hash to the FNV-1a
    /// checksum the generator computed from the C literals. A literal that Rust reads as a
    /// different binary64, a dropped or reordered value, or a swapped column fails here.
    /// Verifies: PHY-024, DEP-009
    #[test]
    fn xy06_tables_match_the_generator_checksum() {
        let lengths = [XYP[0].len(), MFALS.len(), MFAPL.len(), NC.len(), A.len()];
        let erfa = [6, 653, 656, 1309, 4755]; // lint: allow-literal(ERFA xy06.c table lengths MAXPT+1, NFLS, NFPL, NFLS+NFPL, NA; counts, not physical values)
        assert_eq!(lengths, erfa, "ERFA xy06.c table lengths");
        assert_eq!([JAXY.len(), JASC.len(), JAPT.len()], [20, 20, 20]);
        let ints = |t: &'static [u8]| t.iter().map(|&u| word(i64::from(u)));
        let words = XYP
            .iter()
            .flatten()
            .map(|x| x.to_bits())
            .chain(MFALS.iter().flatten().map(|&m| word(i64::from(m))))
            .chain(MFAPL.iter().flatten().map(|&m| word(i64::from(m))))
            .chain(NC.iter().map(|&p| word(i64::from(p))))
            .chain(A.iter().map(|x| x.to_bits()))
            .chain(ints(&JAXY))
            .chain(ints(&JASC))
            .chain(ints(&JAPT));
        assert_eq!(fnv1a64(words), XY06_FNV1A64, "xy06 checksum");
    }

    /// Structural checks that do not depend on the generator: the first luni-solar frequency
    /// is the 18.6-year term in `Ω` alone, the pointers start at amplitude 1, never decrease
    /// and stay inside `A`, and the luni-solar block ends where the planetary block starts.
    /// The walk in [`amplitudes`] relies on these.
    /// Verifies: PHY-024
    #[test]
    fn xy06_tables_have_erfa_layout() {
        assert_eq!(MFALS.first(), Some(&[0, 0, 0, 0, 1]));
        assert_eq!(NC.first(), Some(&1));
        assert!(NC.windows(2).all(|w| w[0] <= w[1]), "nc never decreases");
        assert!(NC.iter().all(|&p| usize::from(p) <= A.len()));
        // Every frequency has at most 20 amplitudes, the length of the usage tables.
        let ends = NC
            .iter()
            .skip(1)
            .map(|&p| usize::from(p))
            .chain(core::iter::once(A.len() + 1));
        assert!(
            NC.iter()
                .zip(ends)
                .all(|(&p, e)| e - usize::from(p) <= JAXY.len())
        );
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
