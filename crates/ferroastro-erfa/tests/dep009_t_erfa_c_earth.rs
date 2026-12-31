// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//! PHY-025 / PHY-024 / CLK-005 / DEP-009 / LIC-004: the Earth rotation angle (`era00`) and the
//! IAU 2006 Greenwich mean sidereal time (`gmst06`) (M7 sub-step 1), the IAU 1982 one (`gmst82`,
//! for TEME; ADR-0023 section 2), and the fourteen IERS 2003 fundamental arguments (`fal03` …
//! `fapa03`) and the IAU 2000A and IAU 2006/2000A nutations (`nut00a`, `nut06a`) (M7 sub-step
//! 2), and the bias-precession-nutation matrices, the CIO locator, the equation of the origins
//! and the apparent sidereal time (`numat`, `num06a`, `pn06`, `pn06a`, `pnm06a`, `bpn2xy`,
//! `s06`, `eors`, `eo06a`, `gst06`, `gst06a`, `ee06a`) (M7 sub-step 3), and the CIP X, Y and the
//! celestial-to-intermediate matrix (`xy06`, `xys06a`, `c2ixys`, `c2i06a`, and the helper `ry`)
//! (M7 sub-step 4), reproduce ERFA 2.0.1's own reference values (`src/t_erfa_c.c`), in `f64` and
//! in double-double (ADR-0018).
//!
//! Expected values and tolerances are the vectors `ERFA-T-ERA00-VALUE`, `ERFA-T-GMST06-VALUE`,
//! `ERFA-T-GMST82-VALUE`, `ERFA-T-FA*03-VALUE`, `ERFA-T-NUT00A-*`, `ERFA-T-NUT06A-*`, and
//! `ERFA-T-NUMAT-*`, `ERFA-T-NUM06A-*`, `ERFA-T-PN06-*`, `ERFA-T-PN06A-*`, `ERFA-T-PNM06A-*`,
//! `ERFA-T-BPN2XY-*`, `ERFA-T-S06-VALUE`, `ERFA-T-EORS-VALUE`, `ERFA-T-EO06A-VALUE`,
//! `ERFA-T-GST06-VALUE`, `ERFA-T-GST06A-VALUE`, `ERFA-T-EE06A-VALUE`, and `ERFA-T-XY06-*`,
//! `ERFA-T-XYS06A-*`, `ERFA-T-C2IXYS-*`, `ERFA-T-C2I06A-*` and `ERFA-T-RY-*` in
//! `tests/vectors/erfa-t_erfa_c-earth.toml`, extracted from `t_erfa_c.c`
//! (`vvd(val, valok, dval)`). The call arguments are repeated here, each line marked with its
//! `t_erfa_c.c` origin.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers: a failed unwrap is a test failure with a clear message"
)]
#![allow(
    clippy::excessive_precision,
    reason = "the t_erfa_c.c inputs are written with all the digits t_erfa_c.c gives, so the text can be compared with the source"
)]

use ferroastro_erfa::{
    Matrix3, bpn2xy, c2i06a, c2ixys, ee06a, eo06a, eors, era00, fad03, fae03, faf03, faju03, fal03,
    falp03, fama03, fame03, fane03, faom03, fapa03, fasa03, faur03, fave03, gmst06, gmst82, gst06,
    gst06a, num06a, numat, nut00a, nut06a, pn06, pn06a, pnm06a, ry, s06, xy06, xys06a,
};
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

/// The argument of every `t_fa*03` call in `t_erfa_c.c` (Julian centuries).
const FA_T: f64 = 0.80; // lint: allow-literal(t_erfa_c.c t_fa*03 input, eraFaXX(0.80))

/// A fundamental-argument routine with the id of its `t_erfa_c.c` vector.
type FundamentalArgument<R> = (&'static str, fn(R) -> R);

/// The fourteen fundamental arguments with the vector of each.
fn fundamental_arguments<R: Real>() -> [FundamentalArgument<R>; 14] {
    [
        ("ERFA-T-FAL03-VALUE", fal03::<R>),
        ("ERFA-T-FALP03-VALUE", falp03::<R>),
        ("ERFA-T-FAF03-VALUE", faf03::<R>),
        ("ERFA-T-FAD03-VALUE", fad03::<R>),
        ("ERFA-T-FAOM03-VALUE", faom03::<R>),
        ("ERFA-T-FAME03-VALUE", fame03::<R>),
        ("ERFA-T-FAVE03-VALUE", fave03::<R>),
        ("ERFA-T-FAE03-VALUE", fae03::<R>),
        ("ERFA-T-FAMA03-VALUE", fama03::<R>),
        ("ERFA-T-FAJU03-VALUE", faju03::<R>),
        ("ERFA-T-FASA03-VALUE", fasa03::<R>),
        ("ERFA-T-FAUR03-VALUE", faur03::<R>),
        ("ERFA-T-FANE03-VALUE", fane03::<R>),
        ("ERFA-T-FAPA03-VALUE", fapa03::<R>),
    ]
}

fn run_nutation<R: Real>(v: &VectorSet) {
    let b = R::NAME;
    // t_fal03 … t_fapa03: vvd(eraFaXX(0.80), …)
    for (id, fa) in fundamental_arguments::<R>() {
        check(v, id, b, fa(d(FA_T)).to_f64());
    }

    // t_nut00a: eraNut00a(2400000.5, 53736.0, &dpsi, &deps)
    let n = nut00a(d::<R>(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_nut00a input)
    check(v, "ERFA-T-NUT00A-DPSI", b, n.dpsi.to_f64());
    check(v, "ERFA-T-NUT00A-DEPS", b, n.deps.to_f64());

    // t_nut06a: eraNut06a(2400000.5, 53736.0, &dpsi, &deps)
    let n = nut06a(d::<R>(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_nut06a input)
    check(v, "ERFA-T-NUT06A-DPSI", b, n.dpsi.to_f64());
    check(v, "ERFA-T-NUT06A-DEPS", b, n.deps.to_f64());
}

/// Check every element of `m` against the vectors `{prefix}11` … `{prefix}33` (ERFA's
/// `rmatn[0][0]` is `…11`).
fn check_matrix<R: Real>(v: &VectorSet, prefix: &str, m: &Matrix3<R>) {
    for (i, row) in m.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            let id = format!("{prefix}{}{}", i + 1, j + 1);
            check(v, &id, R::NAME, x.to_f64());
        }
    }
}

/// The NPB matrix of `t_bpn2xy` (also that of `t_eors` and `t_gst06`, which share one), as
/// `t_erfa_c.c` writes it.
fn t_bpn2xy_matrix<R: Real>() -> Matrix3<R> {
    [
        [
            d(9.999_962_358_680_738e-1), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[0][0])
            d(-2.516_417_057_665_452e-3), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[0][1])
            d(-1.093_569_785_342_370e-3), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[0][2])
        ],
        [
            d(2.516_462_370_370_876e-3), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[1][0])
            d(9.999_968_329_010_883e-1), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[1][1])
            d(4.006_159_587_358_310e-5), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[1][2])
        ],
        [
            d(1.093_465_510_215_479e-3), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[2][0])
            d(-4.281_337_229_063_151e-5), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[2][1])
            d(9.999_994_012_499_173e-1), // lint: allow-literal(t_erfa_c.c t_bpn2xy rbpn[2][2])
        ],
    ]
}

/// The NPB matrix shared by `t_eors` and `t_gst06`, as `t_erfa_c.c` writes it.
fn t_eors_matrix<R: Real>() -> Matrix3<R> {
    [
        [
            d(0.999_998_944_047_610_360_8), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[0][0])
            d(-0.133_288_176_124_001_151_8e-2), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[0][1])
            d(-0.579_076_743_473_008_509_7e-3), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[0][2])
        ],
        [
            d(0.133_285_825_430_895_445_3e-2), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[1][0])
            d(0.999_999_110_904_450_594_4), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[1][1])
            d(-0.409_778_271_040_155_575_9e-4), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[1][2])
        ],
        [
            d(0.579_130_847_216_815_332_0e-3), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[2][0])
            d(0.402_059_566_159_399_439_6e-4), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[2][1])
            d(0.999_999_831_495_457_236_5), // lint: allow-literal(t_erfa_c.c t_eors/t_gst06 rnpb[2][2])
        ],
    ]
}

fn run_npb<R: Real>(v: &VectorSet) {
    let b = R::NAME;
    // t_numat: epsa, dpsi, deps as below; eraNumat(epsa, dpsi, deps, rmatn)
    let m = numat::<R>(
        d(0.409_078_976_335_650_990_0), // lint: allow-literal(t_erfa_c.c t_numat epsa)
        d(-0.963_090_910_711_558_239_3e-5), // lint: allow-literal(t_erfa_c.c t_numat dpsi)
        d(0.406_323_917_400_167_882_6e-4), // lint: allow-literal(t_erfa_c.c t_numat deps)
    );
    check_matrix(v, "ERFA-T-NUMAT-", &m);

    // t_num06a: eraNum06a(2400000.5, 53736, rmatn)
    let m = num06a::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_num06a input)
    check_matrix(v, "ERFA-T-NUM06A-", &m);

    // t_pn06: dpsi, deps as below; eraPn06(2400000.5, 53736.0, dpsi, deps, &epsa, rb, rp, rbp, rn, rbpn)
    let p = pn06::<R>(
        d(2_400_000.5),                     // lint: allow-literal(t_erfa_c.c t_pn06 date1)
        d(53_736.0),                        // lint: allow-literal(t_erfa_c.c t_pn06 date2)
        d(-0.963_255_229_114_933_587_7e-5), // lint: allow-literal(t_erfa_c.c t_pn06 dpsi)
        d(0.406_319_710_662_114_141_4e-4),  // lint: allow-literal(t_erfa_c.c t_pn06 deps)
    );
    check(v, "ERFA-T-PN06-EPSA", b, p.epsa.to_f64());
    check_matrix(v, "ERFA-T-PN06-RB", &p.rb);
    check_matrix(v, "ERFA-T-PN06-RP", &p.rp);
    check_matrix(v, "ERFA-T-PN06-RBP", &p.rbp);
    check_matrix(v, "ERFA-T-PN06-RN", &p.rn);
    check_matrix(v, "ERFA-T-PN06-RBPN", &p.rbpn);

    // t_pn06a: eraPn06a(2400000.5, 53736.0, &dpsi, &deps, &epsa, rb, rp, rbp, rn, rbpn)
    let a = pn06a::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_pn06a input)
    check(v, "ERFA-T-PN06A-DPSI", b, a.nutation.dpsi.to_f64());
    check(v, "ERFA-T-PN06A-DEPS", b, a.nutation.deps.to_f64());
    check(v, "ERFA-T-PN06A-EPSA", b, a.pn.epsa.to_f64());
    check_matrix(v, "ERFA-T-PN06A-RB", &a.pn.rb);
    check_matrix(v, "ERFA-T-PN06A-RP", &a.pn.rp);
    check_matrix(v, "ERFA-T-PN06A-RBP", &a.pn.rbp);
    check_matrix(v, "ERFA-T-PN06A-RN", &a.pn.rn);
    check_matrix(v, "ERFA-T-PN06A-RBPN", &a.pn.rbpn);

    // t_pnm06a: eraPnm06a(2400000.5, 50123.9999, rbpn)
    let m = pnm06a::<R>(d(2_400_000.5), d(50_123.999_9)); // lint: allow-literal(t_erfa_c.c t_pnm06a input)
    check_matrix(v, "ERFA-T-PNM06A-", &m);

    // t_bpn2xy: eraBpn2xy(rbpn, &x, &y)
    let (x, y) = bpn2xy(&t_bpn2xy_matrix::<R>());
    check(v, "ERFA-T-BPN2XY-X", b, x.to_f64());
    check(v, "ERFA-T-BPN2XY-Y", b, y.to_f64());

    // t_s06: x, y as below; eraS06(2400000.5, 53736.0, x, y)
    let s = s06::<R>(
        d(2_400_000.5),                    // lint: allow-literal(t_erfa_c.c t_s06 date1)
        d(53_736.0),                       // lint: allow-literal(t_erfa_c.c t_s06 date2)
        d(0.579_130_848_670_601_100_0e-3), // lint: allow-literal(t_erfa_c.c t_s06 x)
        d(0.402_057_981_673_296_121_9e-4), // lint: allow-literal(t_erfa_c.c t_s06 y)
    );
    check(v, "ERFA-T-S06-VALUE", b, s.to_f64());

    // t_eors: rnpb and s as below; eraEors(rnpb, s)
    let s_eors: R = d(-0.122_004_084_847_227_197_8e-7); // lint: allow-literal(t_erfa_c.c t_eors s)
    let eo = eors(&t_eors_matrix::<R>(), s_eors);
    check(v, "ERFA-T-EORS-VALUE", b, eo.to_f64());

    // t_eo06a: eraEo06a(2400000.5, 53736.0)
    let eo = eo06a::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_eo06a input)
    check(v, "ERFA-T-EO06A-VALUE", b, eo.to_f64());

    // t_gst06: rnpb as in t_eors; eraGst06(2400000.5, 53736.0, 2400000.5, 53736.0, rnpb)
    let theta = gst06::<R>(
        d(2_400_000.5), // lint: allow-literal(t_erfa_c.c t_gst06 input uta)
        d(53_736.0),    // lint: allow-literal(t_erfa_c.c t_gst06 input utb)
        d(2_400_000.5), // lint: allow-literal(t_erfa_c.c t_gst06 input tta)
        d(53_736.0),    // lint: allow-literal(t_erfa_c.c t_gst06 input ttb)
        &t_eors_matrix::<R>(),
    );
    check(v, "ERFA-T-GST06-VALUE", b, theta.to_f64());
    assert_in_0_2pi("gst06", theta);

    // t_gst06a: eraGst06a(2400000.5, 53736.0, 2400000.5, 53736.0)
    let theta = gst06a::<R>(
        d(2_400_000.5), // lint: allow-literal(t_erfa_c.c t_gst06a input uta)
        d(53_736.0),    // lint: allow-literal(t_erfa_c.c t_gst06a input utb)
        d(2_400_000.5), // lint: allow-literal(t_erfa_c.c t_gst06a input tta)
        d(53_736.0),    // lint: allow-literal(t_erfa_c.c t_gst06a input ttb)
    );
    check(v, "ERFA-T-GST06A-VALUE", b, theta.to_f64());
    assert_in_0_2pi("gst06a", theta);

    // t_ee06a: eraEe06a(2400000.5, 53736.0)
    let ee = ee06a::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_ee06a input)
    check(v, "ERFA-T-EE06A-VALUE", b, ee.to_f64());
}

fn run_cip<R: Real>(v: &VectorSet) {
    let b = R::NAME;
    // t_xy06: eraXy06(2400000.5, 53736.0, &x, &y)
    let (x, y) = xy06::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_xy06 input)
    check(v, "ERFA-T-XY06-X", b, x.to_f64());
    check(v, "ERFA-T-XY06-Y", b, y.to_f64());

    // t_xys06a: eraXys06a(2400000.5, 53736.0, &x, &y, &s)
    let (x, y, s) = xys06a::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_xys06a input)
    check(v, "ERFA-T-XYS06A-X", b, x.to_f64());
    check(v, "ERFA-T-XYS06A-Y", b, y.to_f64());
    check(v, "ERFA-T-XYS06A-S", b, s.to_f64());

    // t_c2ixys: x, y, s as below; eraC2ixys(x, y, s, rc2i)
    let m = c2ixys::<R>(
        d(0.579_130_848_670_601_100_0e-3), // lint: allow-literal(t_erfa_c.c t_c2ixys x)
        d(0.402_057_981_673_296_121_9e-4), // lint: allow-literal(t_erfa_c.c t_c2ixys y)
        d(-0.122_004_084_847_227_197_8e-7), // lint: allow-literal(t_erfa_c.c t_c2ixys s)
    );
    check_matrix(v, "ERFA-T-C2IXYS-", &m);

    // t_c2i06a: eraC2i06a(2400000.5, 53736.0, rc2i)
    let m = c2i06a::<R>(d(2_400_000.5), d(53_736.0)); // lint: allow-literal(t_erfa_c.c t_c2i06a input)
    check_matrix(v, "ERFA-T-C2I06A-", &m);

    // t_ry: theta and r as below; eraRy(theta, r)
    let r: Matrix3<R> = [
        [d(2.0), d(3.0), d(2.0)], // lint: allow-literal(t_erfa_c.c t_ry r[0])
        [d(3.0), d(2.0), d(3.0)], // lint: allow-literal(t_erfa_c.c t_ry r[1])
        [d(3.0), d(4.0), d(5.0)], // lint: allow-literal(t_erfa_c.c t_ry r[2])
    ];
    let m = ry(d::<R>(0.345_678_9), r); // lint: allow-literal(t_erfa_c.c t_ry theta)
    check_matrix(v, "ERFA-T-RY-", &m);
}

/// Verifies: PHY-024, DEP-009, LIC-004
#[test]
fn cip_xy_and_celestial_to_intermediate_match_t_erfa_c_in_f64() {
    run_cip::<f64>(&vectors());
}

/// Verifies: PHY-024, DEP-009, LIC-004
#[test]
fn cip_xy_and_celestial_to_intermediate_match_t_erfa_c_in_double_double() {
    run_cip::<DoubleDouble>(&vectors());
}

/// Verifies: PHY-024, PHY-025, DEP-009, LIC-004
#[test]
fn npb_matrices_cio_locator_and_eo_match_t_erfa_c_in_f64() {
    run_npb::<f64>(&vectors());
}

/// Verifies: PHY-024, PHY-025, DEP-009, LIC-004
#[test]
fn npb_matrices_cio_locator_and_eo_match_t_erfa_c_in_double_double() {
    run_npb::<DoubleDouble>(&vectors());
}

/// Verifies: PHY-024, DEP-009, LIC-004
#[test]
fn fundamental_arguments_and_nutation_match_t_erfa_c_in_f64() {
    run_nutation::<f64>(&vectors());
}

/// Verifies: PHY-024, DEP-009, LIC-004
#[test]
fn fundamental_arguments_and_nutation_match_t_erfa_c_in_double_double() {
    run_nutation::<DoubleDouble>(&vectors());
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
