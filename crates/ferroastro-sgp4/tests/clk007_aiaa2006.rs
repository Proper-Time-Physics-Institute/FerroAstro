// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! CLK-007: near-Earth SGP4 against the Appendix E rows of Vallado et al. (2006), AIAA
//! 2006-6753-Rev3 (<https://celestrak.org/publications/AIAA/2006-6753/>), registered before the
//! code in `tests/vectors/sgp4.toml` with the golden tables `tests/goldens/sgp4-aiaa2006-*.csv`.
//!
//! Phased scope (founder decision 2026-12-30, "Phase it: 4 cases first"; ADR-0023 amendment of
//! 2026-12-30): catalogue numbers 5, 6251, 29238 and 88888 must match every row within the
//! registered tolerances. Catalogue numbers 22312, 28057, 28350, 28872 and 29141 are **out of
//! scope for this step**: they depend on the low-eccentricity drag guard, the error and decay
//! thresholds or option 'a' of the Appendix E mode, which neither equation source settles. Their
//! vectors stay registered and unchanged; this test runs them for information only and asserts
//! nothing about their accuracy.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test helpers decoding the golden tables: a malformed row is a test failure"
)]

use ferroastro_sgp4::{Sgp4, Tle};
use ferroastro_vectors::VectorSet;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// In scope for this step.
const IN_SCOPE: [u32; 4] = [5, 6251, 29238, 88888]; // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
/// Deferred, with the open item each depends on (ADR-0023 amendment of 2026-12-30).
const DEFERRED: [(u32, &str); 5] = [
    (
        22312, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "perigee below 98 km; error trap ('modified eccentricity too low') and decay thresholds unsettled",
    ),
    (
        28057, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "very low eccentricity (8.84e-5): the low-eccentricity drag guard (terms, threshold) is unsettled",
    ),
    (
        28350, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "perigee 98-156 km; error trap ('modified eccentricity too low') threshold unsettled",
    ),
    (
        28872, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "sub-orbital error-handling case: error and decay thresholds and codes unsettled",
    ),
    (
        29141, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "last stages of decay: decay threshold and error codes unsettled",
    ),
];

fn golden(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/goldens")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn data_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect()
}

struct Case {
    satnum: u32,
    near_earth: bool,
    line1: String,
    line2: String,
}

fn cases() -> Vec<Case> {
    data_rows(&golden("sgp4-aiaa2006-tle.csv"))
        .into_iter()
        .map(|r| Case {
            satnum: r[1].parse().expect("satnum"),
            near_earth: r[3] == "true",
            line1: r[7].clone(),
            line2: r[8].clone(),
        })
        .collect()
}

/// Catalogue number to rows of (minutes from epoch, position km, velocity km/s).
type Rows = Vec<(f64, [f64; 3], [f64; 3])>;

fn results() -> BTreeMap<u32, Rows> {
    let mut out: BTreeMap<u32, Rows> = BTreeMap::new();
    for r in data_rows(&golden("sgp4-aiaa2006-tcppver.csv")) {
        let f = |i: usize| -> f64 { r[i].parse().expect("number") };
        out.entry(r[1].parse().expect("satnum")).or_default().push((
            f(2),
            [f(3), f(4), f(5)],
            [f(6), f(7), f(8)],
        ));
    }
    out
}

/// Largest component differences (position km, velocity km/s) over a case's printed rows.
fn max_diffs(case: &Case, rows: &Rows) -> Result<(f64, f64), String> {
    let tle = Tle::parse(&case.line1, &case.line2).map_err(|e| e.to_string())?;
    let sgp4 = Sgp4::new(&tle).map_err(|e| e.to_string())?;
    let (mut dp, mut dv) = (0.0_f64, 0.0_f64);
    for (t, p, v) in rows {
        let s = sgp4
            .propagate(*t)
            .map_err(|e| format!("t = {t} min: {e}"))?;
        for k in 0..3 {
            dp = dp.max((s.position_km[k] - p[k]).abs());
            dv = dv.max((s.velocity_km_s[k] - v[k]).abs());
        }
    }
    Ok((dp, dv))
}

/// Verifies: CLK-007
#[test]
fn in_scope_cases_match_every_appendix_e_row() {
    let vectors = VectorSet::load_canonical().expect("vectors");
    let results = results();
    let cases = cases();
    for satnum in IN_SCOPE {
        let case = cases
            .iter()
            .find(|c| c.satnum == satnum)
            .expect("case in the TLE table");
        assert!(case.near_earth, "{satnum} is registered near-Earth");
        let rows = &results[&satnum];
        let (dp, dv) = max_diffs(case, rows).unwrap_or_else(|e| panic!("{satnum}: {e}"));
        println!(
            "{satnum:05}: {} rows, max |dr| = {dp:.3e} km, max |dv| = {dv:.3e} km/s",
            rows.len()
        );
        for (kind, value) in [("POS", dp), ("VEL", dv)] {
            let id = format!("SGP4-AIAA2006-{satnum:05}-{kind}-MAX-DIFF");
            vectors
                .get(&id)
                .expect("registered vector")
                .check(value)
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

/// The phased scope is complete: in-scope and deferred cases together are exactly the registered
/// near-Earth cases, so no case is silently dropped. The deferred cases run for information only.
///
/// Verifies: CLK-007
#[test]
fn deferred_cases_are_explicitly_out_of_scope() {
    let vectors = VectorSet::load_canonical().expect("vectors");
    let near: Vec<u32> = cases()
        .iter()
        .filter(|c| c.near_earth)
        .map(|c| c.satnum)
        .collect();
    let count = vectors
        .get("SGP4-AIAA2006-NEAR-EARTH-CASES")
        .expect("vector");
    #[allow(clippy::cast_precision_loss, reason = "a count of nine")]
    count.check(near.len() as f64).expect("near-Earth count");
    let mut listed: Vec<u32> = IN_SCOPE
        .iter()
        .copied()
        .chain(DEFERRED.iter().map(|d| d.0))
        .collect();
    listed.sort_unstable();
    let mut near_sorted = near.clone();
    near_sorted.sort_unstable();
    assert_eq!(listed, near_sorted);

    let results = results();
    let cases = cases();
    for (satnum, reason) in DEFERRED {
        let case = cases.iter().find(|c| c.satnum == satnum).expect("case");
        let outcome = max_diffs(case, &results[&satnum]);
        println!("{satnum:05}: OUT OF SCOPE ({reason}); informational: {outcome:?}");
    }
}

/// A deep-space element set is refused with `FA-E1803`.
///
/// Verifies: CLK-007
#[test]
fn deep_space_cases_return_the_unsupported_error() {
    let deep: Vec<Case> = cases().into_iter().filter(|c| !c.near_earth).collect();
    let mut refused = 0;
    for c in &deep {
        // 33333-33335 are edited error cases whose printed lines fail the checksum
        let Ok(tle) = Tle::parse(&c.line1, &c.line2) else {
            continue;
        };
        let err = Sgp4::new(&tle).expect_err("deep space must be refused");
        assert_eq!(err.code(), "FA-E1803", "{}: {err}", c.satnum);
        refused += 1;
    }
    assert!(refused >= 20, "{refused}");
}
