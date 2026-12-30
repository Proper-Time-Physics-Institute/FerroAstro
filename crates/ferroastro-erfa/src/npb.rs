// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! Bias-precession-nutation matrices, IAU 2006/2000A: ports of ERFA 2.0.1 `eraNumat`
//! (`src/numat.c`), `eraNum06a` (`src/num06a.c`), `eraPn06` (`src/pn06.c`), `eraPn06a`
//! (`src/pn06a.c`), `eraPnm06a` (`src/pnm06a.c`) and `eraBpn2xy` (`src/bpn2xy.c`).
//!
//! The precession is the IAU 2006 (P03) Fukushima-Williams formulation of Capitaine & Wallace
//! (2006, A&A 450, 855), referred to the GCRS pole, so the frame bias is included; the nutation
//! is IAU 2000A with the IAU 2006 adjustments ([`nut06a`]; Wallace & Capitaine 2006, A&A 459,
//! 981). [`numat`] is the classical nutation matrix of the Explanatory Supplement to the
//! Astronomical Almanac (Seidelmann 1992, section 3.222-3).
//!
//! **Frames and time scale.** Dates are two-part **TT** Julian dates. The matrices act on
//! column vectors, `V(to) = M · V(from)`: [`pnm06a`] and the `rbpn` of [`pn06`] take GCRS
//! vectors to the true equator and equinox of date; `rb` takes GCRS to the mean equator and
//! equinox of J2000.0, `rp` that to the mean equator and equinox of date, `rbp = rp · rb`, and
//! `rn` (and [`numat`], [`num06a`]) the mean to the true equator and equinox of date. The bottom
//! row of a GCRS-to-true matrix is the CIP unit vector in the GCRS; [`bpn2xy`] returns its X and
//! Y components.
//!
//! **Numerics.** At `R = f64` every routine performs ERFA's operations in ERFA's order (the
//! rotations through [`rx`] and [`rz`], the products through [`rxr`]). ERFA's `eraCr` (copy an
//! r-matrix) has no counterpart: [`Matrix3`] is `Copy`, so a returned matrix is already a copy.
//! The bias matrix `rb` is [`pfw06`] evaluated at J2000.0 TT as ERFA calls it, with the date
//! split `(ERFA_DJM0, ERFA_DJM00)`, both exact in binary64.

use crate::consts::{DJM00, DJM0};
use crate::nutation::{Nutation, nut06a};
use crate::precession::{fw2m, obl06, pfw06};
use crate::vecmat::{Matrix3, ir, rx, rxr, rz, tr};
use ferroastro_real::Real;

/// Form the matrix of nutation (ERFA `eraNumat`) from the mean obliquity `epsa` and the nutation
/// `dpsi`, `deps` (radians, with respect to the equinox and ecliptic of date):
/// `R_x(−(ε_A + Δε)) · R_z(−Δψ) · R_x(ε_A)`. The obliquity must be consistent with the model
/// that gave the nutation. The matrix takes the mean equator and equinox of date to the true.
#[must_use]
pub fn numat<R: Real>(epsa: R, dpsi: R, deps: R) -> Matrix3<R> {
    // Build the rotation matrix.
    let r = rx(epsa, ir());
    let r = rz(-dpsi, r);
    rx(-(epsa + deps), r)
}

/// Form the matrix of nutation for a TT date, IAU 2006/2000A (ERFA `eraNum06a`): [`numat`] with
/// the mean obliquity of [`obl06`] and the nutation of [`nut06a`].
#[must_use]
pub fn num06a<R: Real>(date1: R, date2: R) -> Matrix3<R> {
    // Mean obliquity.
    let eps = obl06(date1, date2);
    // Nutation components.
    let Nutation { dpsi: dp, deps: de } = nut06a(date1, date2);
    // Nutation matrix.
    numat(eps, dp, de)
}

/// The results of ERFA `eraPn06` (and, with the nutation, of `eraPn06a`): the mean obliquity and
/// the frame bias, precession and nutation matrices, IAU 2006.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pn06<R: Real = f64> {
    /// `ε_A`: mean obliquity of date, IAU 2006 (radians).
    pub epsa: R,
    /// Frame bias matrix: GCRS to the mean equator and equinox of J2000.0.
    pub rb: Matrix3<R>,
    /// Precession matrix: mean J2000.0 to the mean equator and equinox of date.
    pub rp: Matrix3<R>,
    /// Bias-precession matrix `rp · rb`: GCRS to the mean equator and equinox of date.
    pub rbp: Matrix3<R>,
    /// Nutation matrix: mean to true equator and equinox of date.
    pub rn: Matrix3<R>,
    /// Bias-precession-nutation matrix `rn · rbp`: GCRS to the true equator and equinox of
    /// date. Its bottom row is the CIP unit vector in the GCRS.
    pub rbpn: Matrix3<R>,
}

/// Precession-nutation, IAU 2006 model, for a caller-supplied nutation (ERFA `eraPn06`), at the
/// TT date `date1 + date2`. `dpsi` and `deps` (radians, with respect to the equinox and ecliptic
/// of date) are the caller's; for the utmost accuracy they include the free core nutation and
/// any other correction to the CIP. See [`Pn06`] for the results.
#[must_use]
pub fn pn06<R: Real>(date1: R, date2: R, dpsi: R, deps: R) -> Pn06<R> {
    // Bias-precession Fukushima-Williams angles of J2000.0 = frame bias.
    let b = pfw06(R::from_f64(DJM0), R::from_f64(DJM00));
    // B matrix.
    let r1 = fw2m(b.gamb, b.phib, b.psib, b.epsa);
    let rb = r1;

    // Bias-precession Fukushima-Williams angles of date.
    let a = pfw06(date1, date2);
    // Bias-precession matrix.
    let r2 = fw2m(a.gamb, a.phib, a.psib, a.epsa);
    let rbp = r2;

    // Solve for precession matrix.
    let rt = tr(&r1);
    let rp = rxr(&r2, &rt);

    // Equinox-based bias-precession-nutation matrix.
    let r1 = fw2m(a.gamb, a.phib, a.psib + dpsi, a.epsa + deps);
    let rbpn = r1;

    // Solve for nutation matrix.
    let rt = tr(&r2);
    let rn = rxr(&r1, &rt);

    // Obliquity, mean of date.
    Pn06 {
        epsa: a.epsa,
        rb,
        rp,
        rbp,
        rn,
        rbpn,
    }
}

/// The results of ERFA `eraPn06a`: the IAU 2006/2000A nutation and the [`Pn06`] results for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pn06a<R: Real = f64> {
    /// The nutation `Δψ`, `Δε` of [`nut06a`] (radians).
    pub nutation: Nutation<R>,
    /// The obliquity and matrices of [`pn06`] for that nutation.
    pub pn: Pn06<R>,
}

/// Precession-nutation, IAU 2006/2000A models (ERFA `eraPn06a`), at the TT date
/// `date1 + date2`: [`nut06a`] followed by [`pn06`]. The free core nutation is omitted; to
/// include it, call [`pn06`] with a corrected nutation.
#[must_use]
pub fn pn06a<R: Real>(date1: R, date2: R) -> Pn06a<R> {
    // Nutation.
    let nutation = nut06a(date1, date2);
    // Remaining results.
    let pn = pn06(date1, date2, nutation.dpsi, nutation.deps);
    Pn06a { nutation, pn }
}

/// Form the matrix of precession-nutation including frame bias, equinox based, IAU 2006
/// precession and IAU 2000A nutation (ERFA `eraPnm06a`), at the TT date `date1 + date2`:
/// `V(true of date) = rbpn · V(GCRS)`.
#[must_use]
pub fn pnm06a<R: Real>(date1: R, date2: R) -> Matrix3<R> {
    // Fukushima-Williams angles for frame bias and precession.
    let a = pfw06(date1, date2);
    // Nutation components.
    let Nutation { dpsi: dp, deps: de } = nut06a(date1, date2);
    // Equinox based nutation x precession x bias matrix.
    fw2m(a.gamb, a.phib, a.psib + dp, a.epsa + de)
}

/// Extract from a bias-precession-nutation matrix the X, Y coordinates of the Celestial
/// Intermediate Pole (ERFA `eraBpn2xy`): the first two elements of its bottom row, the CIP unit
/// vector in the GCRS. Returns `(x, y)`.
#[must_use]
pub fn bpn2xy<R: Real>(rbpn: &Matrix3<R>) -> (R, R) {
    // Extract the X,Y coordinates.
    let [x, y, _] = rbpn[2];
    (x, y)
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
