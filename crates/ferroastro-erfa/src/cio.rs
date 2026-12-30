// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! The CIO locator s and the equation of the origins, IAU 2006/2000A: ports of ERFA 2.0.1
//! `eraS06` (`src/s06.c`), `eraEors` (`src/eors.c`) and `eraEo06a` (`src/eo06a.c`).
//!
//! [`s06`] evaluates the series for s + XY/2 of Capitaine, Wallace & Chapront (2003, A&A 412,
//! 567; IERS Conventions 2003, chapter 5), consistent with the IAU 2006 (P03) precession and the
//! IAU 2000A nutation with the P03 adjustments: a polynomial and 66 Fourier terms
//! ([`crate::s06_table`], generated from `s06.c` by `tools/erfa_s06_table.py`), each series
//! summed in reverse order, as ERFA does (no tolerance bound can see the order; the `f64`
//! bit-difference count in `ferroastro-frames`' `ref009_pyerfa_earth` test does, PORTING.md).
//! [`eors`] is Wallace & Capitaine (2006, A&A 459, 981),
//! expression (16): the equation of the origins from an equinox-based NPB matrix and s.
//!
//! **Time scale and frames.** Dates are two-part **TT** Julian dates. s is the difference of
//! the right ascensions of the ascending node of the CIP equator in the GCRS and in the CIP/CIO
//! system; it stays below 0.1″ in 1900-2100 (ERFA's note). The equation of the origins is the
//! distance from the CIO to the true equinox along the CIP equator, so GST = ERA − EO.
//!
//! **Numerics.** At `R = f64` the routines perform ERFA's operations in ERFA's order, with the
//! `sin`, `cos` and `atan2` of the pinned `libm` crate (PARITY-CONTRACT.md, acceptable difference 4). The series
//! coefficients stay binary64 literals in every backend (PORTING.md, divergence 2); the
//! arcsecond-to-radian factor is π/648000 to the backend's precision. Unlike `nut00a`, ERFA does
//! not reduce the series arguments modulo 2π here, and neither does the port.

use crate::fundargs::{fad03, fae03, faf03, fal03, falp03, faom03, fapa03, fave03};
use crate::npb::{bpn2xy, pnm06a};
use crate::precession::{centuries, das2r};
use crate::s06_table::{S0, S1, S2, S3, S4, SP};
use crate::vecmat::Matrix3;
use ferroastro_real::Real;

/// One series of `s06.c`, summed in ERFA's reverse order onto its polynomial coefficient `w`:
/// `w += s·sin(a) + c·cos(a)` with `a = Σ_j nfa[j]·fa[j]` accumulated from zero, left to right.
fn series<R: Real>(mut w: R, terms: &[([i8; 8], [f64; 2])], fa: &[R; 8]) -> R {
    for (nfa, [s, c]) in terms.iter().rev() {
        let mut a = R::ZERO;
        for (&n, &f) in nfa.iter().zip(fa.iter()) {
            a += R::from_i32(i32::from(n)) * f;
        }
        w += R::from_f64(*s) * a.sin() + R::from_f64(*c) * a.cos();
    }
    w
}

/// The CIO locator s, IAU 2006/2000A (ERFA `eraS06`), radians, at the TT date `date1 + date2`,
/// given the CIP coordinates `x`, `y` in the GCRS. The series is for s + XY/2, so the caller
/// supplies X and Y consistent with the date (for example from [`bpn2xy`] of [`pnm06a`]).
#[must_use]
pub fn s06<R: Real>(date1: R, date2: R, x: R, y: R) -> R {
    // Interval between fundamental epoch J2000.0 and current date (JC).
    let t = centuries(date1, date2);

    // Fundamental Arguments (from IERS Conventions 2003): l, l', F, D, Ω, L_Ve, L_E, p_A.
    let fa = [
        fal03(t),
        falp03(t),
        faf03(t),
        fad03(t),
        faom03(t),
        fave03(t),
        fae03(t),
        fapa03(t),
    ];

    // Evaluate s.
    let [p0, p1, p2, p3, p4, p5] = SP.map(R::from_f64);
    let w0 = series(p0, &S0, &fa);
    let w1 = series(p1, &S1, &fa);
    let w2 = series(p2, &S2, &fa);
    let w3 = series(p3, &S3, &fa);
    let w4 = series(p4, &S4, &fa);
    let w5 = p5;

    (w0 + (w1 + (w2 + (w3 + (w4 + w5 * t) * t) * t) * t) * t) * das2r::<R>()
        - x * y / R::from_f64(2.0)
}

/// Equation of the origins (ERFA `eraEors`), radians, from the classical nutation × precession
/// × bias matrix `rnpb` and the CIO locator `s`: the distance between the true equinox and the
/// CIO, equivalently ERA − GST. Wallace & Capitaine (2006), expression (16).
#[must_use]
pub fn eors<R: Real>(rnpb: &Matrix3<R>, s: R) -> R {
    // Evaluate Wallace & Capitaine (2006) expression (16).
    let x = rnpb[2][0];
    let ax = x / (R::ONE + rnpb[2][2]);
    let xs = R::ONE - ax * x;
    let ys = -ax * rnpb[2][1];
    let zs = -x;
    let p = rnpb[0][0] * xs + rnpb[0][1] * ys + rnpb[0][2] * zs;
    let q = rnpb[1][0] * xs + rnpb[1][1] * ys + rnpb[1][2] * zs;
    if p != R::ZERO || q != R::ZERO {
        s - q.atan2(p)
    } else {
        s
    }
}

/// Equation of the origins, IAU 2006 precession and IAU 2000A nutation (ERFA `eraEo06a`),
/// radians, at the TT date `date1 + date2`: [`eors`] of [`pnm06a`] with [`s06`] at the CIP
/// X, Y of that matrix.
#[must_use]
pub fn eo06a<R: Real>(date1: R, date2: R) -> R {
    // Classical nutation x precession x bias matrix.
    let r = pnm06a(date1, date2);
    // Extract CIP coordinates.
    let (x, y) = bpn2xy(&r);
    // The CIO locator, s.
    let s = s06(date1, date2, x, y);
    // Solve for the EO.
    eors(&r, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::s06_table::S06_FNV1A64;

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
    /// lengths (6 polynomial coefficients; 33, 3, 25, 4 and 1 terms, `NS0` … `NS4` in `s06.c`),
    /// and the compiled values hash to the FNV-1a checksum the generator computed from the C
    /// literals. A literal that Rust reads as a different binary64, a dropped or reordered row,
    /// or a swapped column fails here.
    /// Verifies: PHY-024, DEP-009
    #[test]
    fn s06_tables_match_the_generator_checksum() {
        assert_eq!(SP.len(), 6, "ERFA s06.c sp");
        let lengths = [S0.len(), S1.len(), S2.len(), S3.len(), S4.len()];
        assert_eq!(lengths, [33, 3, 25, 4, 1], "ERFA s06.c NS0..NS4");
        let terms = [&S0[..], &S1[..], &S2[..], &S3[..], &S4[..]];
        let words = SP
            .iter()
            .map(|x| x.to_bits())
            .chain(terms.into_iter().flat_map(|t| {
                t.iter().flat_map(|(n, c)| {
                    n.iter()
                        .map(|&m| word(i64::from(m)))
                        .chain(c.iter().map(|x| x.to_bits()))
                })
            }));
        assert_eq!(fnv1a64(words), S06_FNV1A64, "s06 checksum");
    }

    /// Structural check that does not depend on the generator: the first term of order t⁰ is
    /// the 18.6-year term in `Ω` alone, as in ERFA.
    /// Verifies: PHY-024
    #[test]
    fn s06_tables_have_erfa_layout() {
        assert_eq!(S0.first().map(|r| r.0), Some([0, 0, 0, 0, 1, 0, 0, 0]));
        assert_eq!(S4.first().map(|r| r.0), Some([0, 0, 0, 0, 1, 0, 0, 0]));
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
