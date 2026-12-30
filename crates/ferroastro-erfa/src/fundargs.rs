// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! Fundamental arguments of the IERS Conventions (2003): ports of the fourteen ERFA 2.0.1
//! routines `eraFal03` (`src/fal03.c`), `eraFalp03` (`src/falp03.c`), `eraFaf03`
//! (`src/faf03.c`), `eraFad03` (`src/fad03.c`), `eraFaom03` (`src/faom03.c`), `eraFame03`
//! (`src/fame03.c`), `eraFave03` (`src/fave03.c`), `eraFae03` (`src/fae03.c`), `eraFama03`
//! (`src/fama03.c`), `eraFaju03` (`src/faju03.c`), `eraFasa03` (`src/fasa03.c`), `eraFaur03`
//! (`src/faur03.c`), `eraFane03` (`src/fane03.c`) and `eraFapa03` (`src/fapa03.c`).
//!
//! Each takes `t`, **TDB** Julian centuries since J2000.0; TT may be used instead, which makes
//! no significant difference (ERFA's note 1). The Delaunay arguments are those of Simon et al.
//! (1994, A&A 282, 663), the planetary longitudes those of Souchay et al. (1999, A&AS 135, 111)
//! after Simon et al., and the general precession that of Kinoshita & Souchay (1990, Celest.
//! Mech. 48, 187), as adopted in the IERS Conventions (2003, IERS TN 32).
//!
//! **Numerics.** At `R = f64` each routine performs ERFA's operations in ERFA's order (Horner
//! form, then C `fmod`), so the results are ERFA's. The polynomial coefficients are model
//! values and stay binary64 literals in every backend (PORTING.md, divergence 2). The moduli
//! are ERFA's: 1 296 000″ (exact) for the Delaunay arguments, and 2π for the planetary
//! longitudes, which in double-double is 2π to 106 bits rather than ERFA's binary64 `ERFA_D2PI`
//! (as for `anp`). The reduced angle then differs by the number of whole turns times
//! 2π − `ERFA_D2PI` ≈ 2.45e-16 rad: up to about 2e-13 rad over ±2 centuries (Mercury, about
//! 830 turns at t = 2), inside the 1e-12 rad `t_erfa_c.c` bound.
//!
//! **Evidence.** Each routine reproduces its `t_erfa_c.c` value, which ERFA tests at a single
//! argument (t = 0.8), so that check alone cannot catch a wrong time-dependent coefficient.
//! The multi-epoch check is indirect, through the pyerfa golden at 103 TT epochs from 1800 to
//! 2200 (PORTING.md, "Differential evidence"): [`crate::nut00a`] uses [`fal03`], [`faf03`],
//! [`faom03`], [`fapa03`] and [`fame03`] … [`faur03`]; [`crate::s06`] (M7 sub-step 3) uses
//! [`fal03`], [`falp03`], [`faf03`], [`fad03`], [`faom03`], [`fave03`], [`fae03`] and
//! [`fapa03`], and is compared through `eo06a`, `gst06a`, `ee06a` and the `xys06a_s` column.
//! For [`falp03`] and [`fad03`] that check has limited sensitivity: they enter `s06` only
//! through small Fourier amplitudes, so an error of about 2e-11 rad in either (a t^4
//! coefficient off by 3e-7″, at t = 2) stays inside every tolerance bound and is caught only
//! because the `f64` `s06` must match the golden bit for bit (PORTING.md).
//! **[`fane03`] is checked against `t_erfa_c.c` only**: `nut00a` uses its own MHB2000 Neptune
//! longitude, and its one ERFA caller in scope, `eraXy06`, arrives in M7 sub-step 4.

use crate::dtdb::fmod;
use crate::precession::{das2r, horner};
use ferroastro_real::Real;

/// Arcseconds in a full circle (`ERFA_TURNAS`), exact in binary64.
const TURNAS: f64 = 1_296_000.0;

/// `fmod(poly(t), TURNAS) · DAS2R`: the Delaunay-argument pattern of ERFA's `fa*03.c`.
fn delaunay<R: Real>(coefficients: &[f64], t: R) -> R {
    fmod(horner(coefficients, t), R::from_f64(TURNAS)) * das2r()
}

/// `fmod(a + b·t, 2π)`: the planetary-longitude pattern of ERFA's `fa*03.c`.
fn longitude<R: Real>(a: f64, b: f64, t: R) -> R {
    fmod(R::from_f64(a) + R::from_f64(b) * t, R::TAU)
}

/// Mean anomaly of the Moon `l`, radians (ERFA `eraFal03`), at `t` TDB Julian centuries since
/// J2000.0.
#[must_use]
pub fn fal03<R: Real>(t: R) -> R {
    delaunay(
        &[
            485_868.249_036,
            1_717_915_923.217_8,
            31.879_2,
            0.051_635,
            -0.000_244_70,
        ],
        t,
    )
}

/// Mean anomaly of the Sun `l′`, radians (ERFA `eraFalp03`).
#[must_use]
pub fn falp03<R: Real>(t: R) -> R {
    delaunay(
        &[
            1_287_104.793_048,
            129_596_581.048_1,
            -0.553_2,
            0.000_136,
            -0.000_011_49,
        ],
        t,
    )
}

/// Mean longitude of the Moon minus that of the ascending node, `F`, radians (ERFA
/// `eraFaf03`).
#[must_use]
pub fn faf03<R: Real>(t: R) -> R {
    delaunay(
        &[
            335_779.526_232,
            1_739_527_262.847_8,
            -12.751_2,
            -0.001_037,
            0.000_004_17,
        ],
        t,
    )
}

/// Mean elongation of the Moon from the Sun `D`, radians (ERFA `eraFad03`).
#[must_use]
pub fn fad03<R: Real>(t: R) -> R {
    delaunay(
        &[
            1_072_260.703_692,
            1_602_961_601.209_0,
            -6.370_6,
            0.006_593,
            -0.000_031_69,
        ],
        t,
    )
}

/// Mean longitude of the Moon's ascending node `Ω`, radians (ERFA `eraFaom03`).
#[must_use]
pub fn faom03<R: Real>(t: R) -> R {
    delaunay(
        &[
            450_160.398_036,
            -6_962_890.543_1,
            7.472_2,
            0.007_702,
            -0.000_059_39,
        ],
        t,
    )
}

/// Mean longitude of Mercury, radians (ERFA `eraFame03`).
#[must_use]
pub fn fame03<R: Real>(t: R) -> R {
    longitude(4.402_608_842, 2_608.790_314_157_4, t)
}

/// Mean longitude of Venus, radians (ERFA `eraFave03`).
#[must_use]
pub fn fave03<R: Real>(t: R) -> R {
    longitude(3.176_146_697, 1_021.328_554_621_1, t)
}

/// Mean longitude of the Earth, radians (ERFA `eraFae03`).
#[must_use]
pub fn fae03<R: Real>(t: R) -> R {
    longitude(1.753_470_314, 628.307_584_999_1, t)
}

/// Mean longitude of Mars, radians (ERFA `eraFama03`).
#[must_use]
pub fn fama03<R: Real>(t: R) -> R {
    longitude(6.203_480_913, 334.061_242_670_0, t)
}

/// Mean longitude of Jupiter, radians (ERFA `eraFaju03`).
#[must_use]
pub fn faju03<R: Real>(t: R) -> R {
    longitude(0.599_546_497, 52.969_096_264_1, t)
}

/// Mean longitude of Saturn, radians (ERFA `eraFasa03`).
#[must_use]
pub fn fasa03<R: Real>(t: R) -> R {
    longitude(0.874_016_757, 21.329_910_496_0, t)
}

/// Mean longitude of Uranus, radians (ERFA `eraFaur03`).
#[must_use]
pub fn faur03<R: Real>(t: R) -> R {
    longitude(5.481_293_872, 7.478_159_856_7, t)
}

/// Mean longitude of Neptune, radians (ERFA `eraFane03`).
#[must_use]
pub fn fane03<R: Real>(t: R) -> R {
    longitude(5.311_886_287, 3.813_303_563_8, t)
}

/// General accumulated precession in longitude `p_A`, radians (ERFA `eraFapa03`). Not reduced
/// modulo 2π, as in ERFA.
#[must_use]
pub fn fapa03<R: Real>(t: R) -> R {
    (R::from_f64(0.024_381_750) + R::from_f64(0.000_005_386_91) * t) * t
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
