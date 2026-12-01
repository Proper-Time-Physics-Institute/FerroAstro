// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Thin check that the pinned ferro-fidelity commit, reached through the `ferroastro-real` shim,
//! still meets FerroAstro's DEP-012, NUM-006 and DEP-007 (ADR-0017).
//!
//! The full evidence (the ulp-bound property tests against `astro-float`, the backend tests and
//! the `REAL-*` vectors) moved with the crate and lives in ferro-fidelity at the pinned commit
//! (its NUM-002, NUM-003 and DEP-007). The checks here use no vector: every expected value is
//! computed exactly. Powers of two and small integers are exact in binary64, and the square of
//! `1 + 2⁻³⁰` is `1 + 2⁻²⁹ + 2⁻⁶⁰`, whose 61-bit significand fits in a double-double (and in
//! binary128) without rounding, so a correctly rounded backend must return it bit for bit.

#![cfg_attr(all(feature = "f128", fa_nightly), feature(f128))]
// `fa_nightly` is set only by the CI `f128` job (RUSTFLAGS="--cfg fa_nightly", on its pinned
// nightly). The shim has no build script to declare it, and a check-cfg list in the root
// [workspace.lints] is not supported by tools/lint_canary.py, so the lint is allowed here only.
#![allow(
    unexpected_cfgs,
    reason = "fa_nightly comes from the CI f128 job's RUSTFLAGS (ADR-0017)"
)]

use ferroastro_real::{DoubleDouble, Real};

/// `1 + 2⁻³⁰` as a double-double, and the exact parts `(1 + 2⁻²⁹, 2⁻⁶⁰)` of its square.
fn exact_square_case() -> (DoubleDouble, (f64, f64)) {
    let one = DoubleDouble::ONE;
    let x = one + one.ldexp(-30);
    let expected = ((one + one.ldexp(-29)).hi(), one.ldexp(-60).hi());
    (x, expected)
}

/// The f64 backend is the inherent binary64 arithmetic, bit for bit ("zero-cost f64").
///
/// Verifies: NUM-006
#[test]
fn f64_backend_through_shim_is_inherent_binary64() {
    let three = <f64 as Real>::from_i32(3);
    let seven = <f64 as Real>::from_i32(7);
    let a = <f64 as Real>::ONE / three;
    let b = <f64 as Real>::sqrt(seven);
    let pairs = [
        (a + b, f64::from(1) / f64::from(3) + f64::from(7).sqrt()),
        (a * b, (f64::from(1) / f64::from(3)) * f64::from(7).sqrt()),
        (<f64 as Real>::mul_add(a, b, three), a.mul_add(b, three)),
        (<f64 as Real>::recip(b), f64::from(7).sqrt().recip()),
    ];
    for (via_real, inherent) in pairs {
        assert_eq!(via_real.to_bits(), inherent.to_bits());
    }
    assert_eq!(<f64 as Real>::NAME, "f64");
}

/// The double-double backend returns an exactly representable product exactly (error 0, within
/// every DEP-012 bound), and keeps a low word that binary64 loses.
///
/// Verifies: DEP-012, NUM-006
#[test]
fn double_double_through_shim_squares_exactly() {
    let (x, (hi, lo)) = exact_square_case();
    let sq = x * x;
    assert_eq!(sq.hi().to_bits(), hi.to_bits());
    assert_eq!(sq.lo().to_bits(), lo.to_bits());
    // Subtracting the leading part leaves exactly 2⁻⁶⁰; in binary64 (x.hi()²) it is rounded away.
    let rest = sq - DoubleDouble::from_f64(hi);
    assert_eq!(rest.hi().to_bits(), lo.to_bits());
    assert_eq!(rest.lo().to_bits(), DoubleDouble::ZERO.lo().to_bits());
    let f = x.hi() * x.hi();
    assert_eq!(f.to_bits(), hi.to_bits());
    assert_eq!(DoubleDouble::NAME, "double-double");
}

/// The nightly-only binary128 backend, reached through the shim's forwarded `f128` feature,
/// computes the same exact square and agrees with the double-double one bit for bit.
///
/// Compiled out on stable; the `f128` job in `.github/workflows/ci.yml` runs it on a pinned
/// nightly and fails if it is compiled out there.
///
/// Verifies: DEP-007
#[cfg(all(feature = "f128", fa_nightly))]
#[test]
fn f128_backend_through_shim_squares_exactly() {
    const { assert!(ferroastro_real::F128_AVAILABLE) };
    let (x, (hi, lo)) = exact_square_case();
    let q = <f128 as Real>::from_f64(x.hi());
    let sq = q * q;
    assert_eq!(
        sq.to_bits(),
        <f128 as Real>::from_parts(hi, lo).to_bits(),
        "f128 square of 1 + 2^-30"
    );
    let (qh, ql) = sq.to_parts();
    let dd = x * x;
    assert_eq!(
        (qh.to_bits(), ql.to_bits()),
        (dd.hi().to_bits(), dd.lo().to_bits())
    );
    assert_eq!(<f128 as Real>::NAME, "f128");
}
