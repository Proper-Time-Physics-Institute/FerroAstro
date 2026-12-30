// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! CLK-005: the IAU 1982 Greenwich mean sidereal time (`gmst82`, for TEME; ADR-0023 section 2)
//! at many UT1 dates, against the published IAU 1982 expression evaluated independently in
//! double-double, in `f64` and double-double.
//!
//! The `t_erfa_c.c` check (`dep009_t_erfa_c_earth.rs`) uses one date near J2000, where the
//! `Tu'²` and `Tu'³` terms are too small to see. This test spans `Tu' = −2.007 … +2.007`
//! (1800–2200), where the cubic term reaches 5e-5 s.
//!
//! Oracle: the coefficients `IAU1982-GMST0H-A` … `-D` and `IAU1982-RATIO-R0` … `-R2` in
//! `tests/vectors/iau1982-gmst.toml`, transcribed from IERS Conventions (1996), chapter 5, which
//! quotes Aoki et al. 1982 (not from ERFA). The reference uses the published two-step form: GMST
//! at 0 h UT1 from the cubic in `Tu'` taken at 0 h, plus `r(Tu')` times the UT1 seconds since
//! 0 h. `gmst82` (the ERFA arrangement) instead evaluates the cubic at the instant itself, with
//! its constant term moved by 12 h. The bounds are `GMST82-IAU1982-TWO-STEP-MAX-DIFF` (`f64`,
//! set by `f64` round-off) and `GMST82-IAU1982-TWO-STEP-MAX-DIFF-DD` (double-double, set by the
//! second-order terms the two-step form drops), so the double-double run also catches a loss of
//! double-double precision. The Julian-date constants `DJ00`
//! (JD 2451545.0, the 2000 January 1 12 h origin of `Tu'`), `DJC` (36525 days per Julian
//! century) and `DAYSEC` (86400 s) are definitions, checked against their decimals by the
//! `consts.rs` unit test.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers: a failed unwrap is a test failure with a clear message"
)]

use ferroastro_erfa::{DAYSEC, DJ00, DJC, anpm, gmst82};
use ferroastro_real::{DoubleDouble, Real};
use ferroastro_vectors::VectorSet;

/// Half-width of the date grid, in steps: dates `k = −HALF … HALF`.
const HALF: i32 = 100; // lint: allow-literal(sampling: number of grid steps, not a physical value)
/// Grid step in days. 733 is not a multiple of a year or of 7, so the dates fall on varied
/// days of the year; 100 steps reach 73 300 days = 2.007 centuries on each side of J2000.0.
const STEP_DAYS: f64 = 733.0; // lint: allow-literal(sampling: grid step in days, not a physical value)
/// The fraction of day of row `k` is `((k + HALF) · FRAC_MUL mod FRAC_DIV) / FRAC_DIV`, a
/// deterministic scatter over `[0, 1)` that includes 0 h.
const FRAC_MUL: i32 = 37; // lint: allow-literal(sampling: fraction scatter multiplier)
const FRAC_DIV: i32 = 101; // lint: allow-literal(sampling: fraction scatter modulus)

fn vectors() -> VectorSet {
    VectorSet::load_canonical().unwrap()
}

fn value(v: &VectorSet, id: &str) -> DoubleDouble {
    DoubleDouble::from_f64(v.get(id).unwrap().value().unwrap())
}

/// The published IAU 1982 coefficients, as double-double from their binary64 values.
struct Iau1982 {
    a: DoubleDouble,
    b: DoubleDouble,
    c: DoubleDouble,
    d: DoubleDouble,
    r0: DoubleDouble,
    r1: DoubleDouble,
    r2: DoubleDouble,
}

impl Iau1982 {
    fn load(v: &VectorSet) -> Self {
        Self {
            a: value(v, "IAU1982-GMST0H-A"),
            b: value(v, "IAU1982-GMST0H-B"),
            c: value(v, "IAU1982-GMST0H-C"),
            d: value(v, "IAU1982-GMST0H-D"),
            r0: value(v, "IAU1982-RATIO-R0"),
            r1: value(v, "IAU1982-RATIO-R1"),
            r2: value(v, "IAU1982-RATIO-R2"),
        }
    }

    /// GMST in radians, `[0, 2π)`, at UT1 = `jd0h + frac` (Julian date of 0 h UT1 plus the
    /// fraction of the day), by expressions (i) and (ii) of IERS Conventions (1996) chapter 5.
    fn gmst(&self, jd0h: f64, frac: f64) -> DoubleDouble {
        let dd = DoubleDouble::from_f64;
        // Tu' at 0 h UT1: days since 2000 January 1, 12 h UT1 (±0.5, ±1.5, …) over 36525.
        let tu = (dd(jd0h) - dd(DJ00)) / dd(DJC);
        let gmst0h = self.a + tu * (self.b + tu * (self.c + tu * self.d));
        let r = self.r0 + tu * (self.r1 + tu * self.r2);
        let seconds = gmst0h + r * (dd(frac) * dd(DAYSEC));
        let day = dd(DAYSEC);
        let reduced = seconds - (seconds / day).floor() * day;
        reduced * DoubleDouble::TAU / day
    }
}

/// Row `k` of the grid: (JD of 0 h UT1, fraction of day).
fn date(k: i32) -> (f64, f64) {
    // Exact in binary64: whole and half days below 2^52.
    let jd0h = f64::from(k).mul_add(STEP_DAYS, DJ00 - 0.5);
    let frac = f64::from(((k + HALF) * FRAC_MUL) % FRAC_DIV) / f64::from(FRAC_DIV);
    (jd0h, frac)
}

fn run<R: Real>(v: &VectorSet, id: &str) {
    let model = Iau1982::load(v);
    let (mut max, mut at, mut n) = (0.0_f64, String::new(), 0_usize);
    let mut tu_min_max = (f64::MAX, f64::MIN);
    for k in -HALF..=HALF {
        let (jd0h, frac) = date(k);
        let tu = (jd0h - DJ00) / DJC;
        tu_min_max = (tu_min_max.0.min(tu), tu_min_max.1.max(tu));
        let reference = model.gmst(jd0h, frac);
        // ERFA orders the two parts itself; call it both ways.
        for (p1, p2) in [(jd0h, frac), (frac, jd0h)] {
            let theta = gmst82(R::from_f64(p1), R::from_f64(p2));
            assert!(
                theta >= R::ZERO && theta < R::TAU,
                "gmst82 = {} outside [0, 2π) at k = {k} ({})",
                theta.to_f64(),
                R::NAME
            );
            let (hi, lo) = theta.to_parts();
            let diff = anpm(DoubleDouble::from_parts(hi, lo) - reference)
                .abs()
                .to_f64();
            assert!(diff.is_finite());
            n += 1;
            if diff > max {
                max = diff;
                at = format!("k = {k}, JD {jd0h} + {frac}, parts ({p1}, {p2})");
            }
        }
    }
    // The cubic term is visible only far from J2000.0; the grid must reach both ends.
    assert!(
        tu_min_max.0 < -2.0 && tu_min_max.1 > 2.0,
        "grid spans Tu' {tu_min_max:?}, not beyond ±2 centuries"
    );
    println!(
        "{id} {:<14} {n} comparisons, Tu' {:.3}..{:.3}, max |diff| {max:.3e} rad (at {at})",
        R::NAME,
        tu_min_max.0,
        tu_min_max.1
    );
    if let Err(e) = v.get(id).unwrap().check(max) {
        panic!("{}: {e}", R::NAME);
    }
}

/// Verifies: CLK-005
#[test]
fn gmst82_matches_the_iau1982_expression_1800_2200_in_f64() {
    run::<f64>(&vectors(), "GMST82-IAU1982-TWO-STEP-MAX-DIFF");
}

/// Verifies: CLK-005
#[test]
fn gmst82_matches_the_iau1982_expression_1800_2200_in_double_double() {
    run::<DoubleDouble>(&vectors(), "GMST82-IAU1982-TWO-STEP-MAX-DIFF-DD");
}
