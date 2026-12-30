// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! The series for s + XY/2 of the IAU 2006/2000A CIO locator: the polynomial `sp` and the
//! Fourier terms `s0` … `s4`, copied with their literal text from ERFA 2.0.1 `src/s06.c` by
//! `tools/erfa_s06_table.py`. Do not edit by hand.
//!
//! Input `s06.c` SHA-256: 6ad19dd59c3150d9f065b3f76d254c1cf3adb0cb6bacd6422c1dc6b6f14122ea.
//!
//! Units: arcseconds (`s0`: arcseconds; `s1` … `s4`: arcseconds per Julian century to the
//! power 1 … 4). Rows are in ERFA's order; [`crate::s06`] sums each series in reverse order, as
//! ERFA does. The FNV-1a checksum at the end is computed by the generator from the C literals
//! and re-checked by a unit test in `cio.rs`. The ERFA licence is at the end of this file.

/// ERFA `sp`: the polynomial part of s + XY/2, coefficients of t⁰ … t⁵, arcseconds.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static SP: [f64; 6] = [
    94.00e-6,
    3808.65e-6,
    -122.68e-6,
    -72574.11e-6,
    27.98e-6,
    15.62e-6,
];

/// ERFA `s0`: terms of order t^0, `([l, l', F, D, Ω, L_Ve, L_E, p_A] multipliers,
/// [s, c])`, where the term is `s·sin(a) + c·cos(a)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static S0: [([i8; 8], [f64; 2]); 33] = [
    ([0, 0, 0, 0, 1, 0, 0, 0], [-2640.73e-6, 0.39e-6]),
    ([0, 0, 0, 0, 2, 0, 0, 0], [-63.53e-6, 0.02e-6]),
    ([0, 0, 2, -2, 3, 0, 0, 0], [-11.75e-6, -0.01e-6]),
    ([0, 0, 2, -2, 1, 0, 0, 0], [-11.21e-6, -0.01e-6]),
    ([0, 0, 2, -2, 2, 0, 0, 0], [4.57e-6, 0.00e-6]),
    ([0, 0, 2, 0, 3, 0, 0, 0], [-2.02e-6, 0.00e-6]),
    ([0, 0, 2, 0, 1, 0, 0, 0], [-1.98e-6, 0.00e-6]),
    ([0, 0, 0, 0, 3, 0, 0, 0], [1.72e-6, 0.00e-6]),
    ([0, 1, 0, 0, 1, 0, 0, 0], [1.41e-6, 0.01e-6]),
    ([0, 1, 0, 0, -1, 0, 0, 0], [1.26e-6, 0.01e-6]),
    ([1, 0, 0, 0, -1, 0, 0, 0], [0.63e-6, 0.00e-6]),
    ([1, 0, 0, 0, 1, 0, 0, 0], [0.63e-6, 0.00e-6]),
    ([0, 1, 2, -2, 3, 0, 0, 0], [-0.46e-6, 0.00e-6]),
    ([0, 1, 2, -2, 1, 0, 0, 0], [-0.45e-6, 0.00e-6]),
    ([0, 0, 4, -4, 4, 0, 0, 0], [-0.36e-6, 0.00e-6]),
    ([0, 0, 1, -1, 1, -8, 12, 0], [0.24e-6, 0.12e-6]),
    ([0, 0, 2, 0, 0, 0, 0, 0], [-0.32e-6, 0.00e-6]),
    ([0, 0, 2, 0, 2, 0, 0, 0], [-0.28e-6, 0.00e-6]),
    ([1, 0, 2, 0, 3, 0, 0, 0], [-0.27e-6, 0.00e-6]),
    ([1, 0, 2, 0, 1, 0, 0, 0], [-0.26e-6, 0.00e-6]),
    ([0, 0, 2, -2, 0, 0, 0, 0], [0.21e-6, 0.00e-6]),
    ([0, 1, -2, 2, -3, 0, 0, 0], [-0.19e-6, 0.00e-6]),
    ([0, 1, -2, 2, -1, 0, 0, 0], [-0.18e-6, 0.00e-6]),
    ([0, 0, 0, 0, 0, 8, -13, -1], [0.10e-6, -0.05e-6]),
    ([0, 0, 0, 2, 0, 0, 0, 0], [-0.15e-6, 0.00e-6]),
    ([2, 0, -2, 0, -1, 0, 0, 0], [0.14e-6, 0.00e-6]),
    ([0, 1, 2, -2, 2, 0, 0, 0], [0.14e-6, 0.00e-6]),
    ([1, 0, 0, -2, 1, 0, 0, 0], [-0.14e-6, 0.00e-6]),
    ([1, 0, 0, -2, -1, 0, 0, 0], [-0.14e-6, 0.00e-6]),
    ([0, 0, 4, -2, 4, 0, 0, 0], [-0.13e-6, 0.00e-6]),
    ([0, 0, 2, -2, 4, 0, 0, 0], [0.11e-6, 0.00e-6]),
    ([1, 0, -2, 0, -3, 0, 0, 0], [-0.11e-6, 0.00e-6]),
    ([1, 0, -2, 0, -1, 0, 0, 0], [-0.11e-6, 0.00e-6]),
];

/// ERFA `s1`: terms of order t^1, `([l, l', F, D, Ω, L_Ve, L_E, p_A] multipliers,
/// [s, c])`, where the term is `s·sin(a) + c·cos(a)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static S1: [([i8; 8], [f64; 2]); 3] = [
    ([0, 0, 0, 0, 2, 0, 0, 0], [-0.07e-6, 3.57e-6]),
    ([0, 0, 0, 0, 1, 0, 0, 0], [1.73e-6, -0.03e-6]),
    ([0, 0, 2, -2, 3, 0, 0, 0], [0.00e-6, 0.48e-6]),
];

/// ERFA `s2`: terms of order t^2, `([l, l', F, D, Ω, L_Ve, L_E, p_A] multipliers,
/// [s, c])`, where the term is `s·sin(a) + c·cos(a)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static S2: [([i8; 8], [f64; 2]); 25] = [
    ([0, 0, 0, 0, 1, 0, 0, 0], [743.52e-6, -0.17e-6]),
    ([0, 0, 2, -2, 2, 0, 0, 0], [56.91e-6, 0.06e-6]),
    ([0, 0, 2, 0, 2, 0, 0, 0], [9.84e-6, -0.01e-6]),
    ([0, 0, 0, 0, 2, 0, 0, 0], [-8.85e-6, 0.01e-6]),
    ([0, 1, 0, 0, 0, 0, 0, 0], [-6.38e-6, -0.05e-6]),
    ([1, 0, 0, 0, 0, 0, 0, 0], [-3.07e-6, 0.00e-6]),
    ([0, 1, 2, -2, 2, 0, 0, 0], [2.23e-6, 0.00e-6]),
    ([0, 0, 2, 0, 1, 0, 0, 0], [1.67e-6, 0.00e-6]),
    ([1, 0, 2, 0, 2, 0, 0, 0], [1.30e-6, 0.00e-6]),
    ([0, 1, -2, 2, -2, 0, 0, 0], [0.93e-6, 0.00e-6]),
    ([1, 0, 0, -2, 0, 0, 0, 0], [0.68e-6, 0.00e-6]),
    ([0, 0, 2, -2, 1, 0, 0, 0], [-0.55e-6, 0.00e-6]),
    ([1, 0, -2, 0, -2, 0, 0, 0], [0.53e-6, 0.00e-6]),
    ([0, 0, 0, 2, 0, 0, 0, 0], [-0.27e-6, 0.00e-6]),
    ([1, 0, 0, 0, 1, 0, 0, 0], [-0.27e-6, 0.00e-6]),
    ([1, 0, -2, -2, -2, 0, 0, 0], [-0.26e-6, 0.00e-6]),
    ([1, 0, 0, 0, -1, 0, 0, 0], [-0.25e-6, 0.00e-6]),
    ([1, 0, 2, 0, 1, 0, 0, 0], [0.22e-6, 0.00e-6]),
    ([2, 0, 0, -2, 0, 0, 0, 0], [-0.21e-6, 0.00e-6]),
    ([2, 0, -2, 0, -1, 0, 0, 0], [0.20e-6, 0.00e-6]),
    ([0, 0, 2, 2, 2, 0, 0, 0], [0.17e-6, 0.00e-6]),
    ([2, 0, 2, 0, 2, 0, 0, 0], [0.13e-6, 0.00e-6]),
    ([2, 0, 0, 0, 0, 0, 0, 0], [-0.13e-6, 0.00e-6]),
    ([1, 0, 2, -2, 2, 0, 0, 0], [-0.12e-6, 0.00e-6]),
    ([0, 0, 2, 0, 0, 0, 0, 0], [-0.11e-6, 0.00e-6]),
];

/// ERFA `s3`: terms of order t^3, `([l, l', F, D, Ω, L_Ve, L_E, p_A] multipliers,
/// [s, c])`, where the term is `s·sin(a) + c·cos(a)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static S3: [([i8; 8], [f64; 2]); 4] = [
    ([0, 0, 0, 0, 1, 0, 0, 0], [0.30e-6, -23.42e-6]),
    ([0, 0, 2, -2, 2, 0, 0, 0], [-0.03e-6, -1.46e-6]),
    ([0, 0, 2, 0, 2, 0, 0, 0], [-0.01e-6, -0.25e-6]),
    ([0, 0, 0, 0, 2, 0, 0, 0], [0.00e-6, 0.23e-6]),
];

/// ERFA `s4`: terms of order t^4, `([l, l', F, D, Ω, L_Ve, L_E, p_A] multipliers,
/// [s, c])`, where the term is `s·sin(a) + c·cos(a)`.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
#[rustfmt::skip]
pub(crate) static S4: [([i8; 8], [f64; 2]); 1] = [
    ([0, 0, 0, 0, 1, 0, 0, 0], [-0.26e-6, -0.01e-6]),
];

/// FNV-1a 64-bit checksum of [`SP`], [`S0`], [`S1`], [`S2`], [`S3`] and [`S4`], in that order,
/// as the generator parsed the C source: each `SP` value's binary64 bits as a little-endian
/// `u64`, then per row of each series each multiplier as a little-endian `i64` and each
/// coefficient's binary64 bits as a little-endian `u64`.
#[cfg(test)]
pub(crate) const S06_FNV1A64: u64 = 0x7b6d_b1f3_38ba_bb86;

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
