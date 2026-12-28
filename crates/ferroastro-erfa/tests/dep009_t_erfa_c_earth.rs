// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! PHY-025 / CLK-005 / DEP-009 / LIC-004: the Earth rotation angle (`era00`), the IAU 2006
//! Greenwich mean sidereal time (`gmst06`) and the IAU 1982 one (`gmst82`, for TEME) reproduce
//! ERFA 2.0.1's own reference values (`src/t_erfa_c.c`), in `f64` and in double-double
//! (ADR-0018, M7 sub-step 1; ADR-0023 section 2, TEME).
//!
//! Expected values and tolerances are the vectors `ERFA-T-ERA00-VALUE`, `ERFA-T-GMST06-VALUE` and
//! `ERFA-T-GMST82-VALUE` in `tests/vectors/erfa-t_erfa_c-earth.toml`, extracted from `t_erfa_c.c`
//! (`vvd(val, valok, dval)`). The call arguments are repeated here, each line marked with its
//! `t_erfa_c.c` origin.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers: a failed unwrap is a test failure with a clear message"
)]

use ferroastro_erfa::{era00, gmst06, gmst82};
use ferroastro_real::{DoubleDouble, Real};
use ferroastro_vectors::VectorSet;

fn vectors() -> VectorSet {
    VectorSet::load_canonical().unwrap()
}

/// Check `measured` against vector `id`, print the deviation, return it.
fn check(v: &VectorSet, id: &str, backend: &str, measured: f64) -> f64 {
    let diff = v
        .get(id)
        .unwrap()
        .check(measured)
        .unwrap_or_else(|e| panic!("{backend}: {e}"));
    println!("{id:<22} {backend:<14} measured {measured:<24e} |diff| {diff:e}");
    diff
}

fn d<R: Real>(x: f64) -> R {
    R::from_f64(x)
}

/// ERFA returns both angles in `0 ≤ θ < 2π` (`eraAnp`); a range check, not a tolerance.
fn assert_in_0_2pi<R: Real>(name: &str, x: R) {
    assert!(
        x >= R::ZERO && x < R::TAU,
        "{name} = {} outside [0, 2π) ({})",
        x.to_f64(),
        R::NAME
    );
}

fn run<R: Real>(v: &VectorSet) {
    let b = R::NAME;
    // t_era00: eraEra00(2400000.5, 54388.0)
    let era = era00(d::<R>(2_400_000.5), d(54_388.0)); // lint: allow-literal(t_erfa_c.c t_era00 input)
    check(v, "ERFA-T-ERA00-VALUE", b, era.to_f64());
    assert_in_0_2pi("era00", era);

    // t_gmst06: eraGmst06(2400000.5, 53736.0, 2400000.5, 53736.0)
    let theta = gmst06(
        d::<R>(2_400_000.5), // lint: allow-literal(t_erfa_c.c t_gmst06 input uta)
        d(53_736.0),         // lint: allow-literal(t_erfa_c.c t_gmst06 input utb)
        d(2_400_000.5),      // lint: allow-literal(t_erfa_c.c t_gmst06 input tta)
        d(53_736.0),         // lint: allow-literal(t_erfa_c.c t_gmst06 input ttb)
    );
    check(v, "ERFA-T-GMST06-VALUE", b, theta.to_f64());
    assert_in_0_2pi("gmst06", theta);
}

fn run_gmst82<R: Real>(v: &VectorSet) {
    // t_gmst82: eraGmst82(2400000.5, 53736.0)
    let theta = gmst82(d::<R>(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_gmst82 input)
    check(v, "ERFA-T-GMST82-VALUE", R::NAME, theta.to_f64());
    assert_in_0_2pi("gmst82", theta);
}

/// Verifies: PHY-025, DEP-009, LIC-004
#[test]
fn era00_and_gmst06_match_t_erfa_c_in_f64() {
    run::<f64>(&vectors());
}

/// Verifies: PHY-025, DEP-009, LIC-004
#[test]
fn era00_and_gmst06_match_t_erfa_c_in_double_double() {
    run::<DoubleDouble>(&vectors());
}

/// Verifies: CLK-005, DEP-009, LIC-004
#[test]
fn gmst82_matches_t_erfa_c_in_f64() {
    run_gmst82::<f64>(&vectors());
}

/// Verifies: CLK-005, DEP-009, LIC-004
#[test]
fn gmst82_matches_t_erfa_c_in_double_double() {
    run_gmst82::<DoubleDouble>(&vectors());
}

// The expected values (and the call arguments quoted with them) are copied from ERFA 2.0.1
// `src/t_erfa_c.c`; their ERFA notice, conditions and disclaimer follow (BSD-3-Clause,
// clause 1; DEP-009, PR #13 judge review LIC-2).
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
