// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! CLK-007: near-Earth SGP4 against the Appendix E rows of Vallado et al. (2006), AIAA
//! 2006-6753-Rev3 (<https://celestrak.org/publications/AIAA/2006-6753/>), registered before the
//! code in `tests/vectors/sgp4.toml` with the golden tables `tests/goldens/sgp4-aiaa2006-*.csv`.
//!
//! Phased scope (founder decision 2026-12-30, "Phase it: 4 cases first"; ADR-0023 amendment of
//! 2026-12-30): catalogue numbers 5, 6251, 29238 and 88888 must match every row within the
//! registered tolerances, and each must have exactly its registered number of rows (13, 25, 13
//! and 13). Catalogue numbers 22312, 28057, 28350, 28872 and 29141 are **out of scope for this
//! step**: they depend on the low-eccentricity drag guard, the error and decay thresholds or
//! option 'a' of the Appendix E mode, which neither equation source settles. Their vectors stay
//! registered and unchanged. **The crate does not refuse them.** What each returns today is pinned
//! below (`DEFERRED`), so that the documentation cannot drift from the behaviour:
//!
//! * 22312: states for the first 22 rows; `FA-E1804` at the last printed row (474.2028672 min),
//!   where the mean eccentricity has become negative.
//! * 28057: `Ok` states for all 25 rows, outside the position and velocity tolerances.
//! * 28350: states for the first 9 rows (to 960 min); `FA-E1804` for the last 4 (1080 to 1440 min),
//!   where the mean eccentricity has become negative.
//! * 28872: `FA-E1804` at initialisation (`η ≥ 1`).
//! * 29141: `Ok` states for all 22 rows, outside the tolerances (about 31 km at 420 min), and `Ok`
//!   states below the Earth's equatorial radius at the requested stop (440 min): no decay check.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test helpers decoding the golden tables: a malformed row is a test failure"
)]

use ferroastro_sgp4::constants::XKMPER_KM;
use ferroastro_sgp4::{Sgp4, Tle};
use ferroastro_vectors::VectorSet;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// In scope for this step, with the number of Appendix E rows each must have (the counts stated
/// in the `quantity` text of the case's registered vectors).
const IN_SCOPE: [(u32, usize); 4] = [
    (5, 13),
    (6251, 25), // lint: allow-literal(catalogue number naming the phased scope, not a physical value)
    (29238, 13), // lint: allow-literal(catalogue number naming the phased scope, not a physical value)
    (88888, 13), // lint: allow-literal(catalogue number naming the phased scope, not a physical value)
];

/// What a deferred case returns today over its printed rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Today {
    /// `Sgp4::new` returns `FA-E1804`.
    RefusedAtInitialisation,
    /// The first `ok_rows` rows give states within the registered tolerances; every later row
    /// returns `FA-E1804`.
    StatesThenUnsettled { ok_rows: usize },
    /// Every row gives an `Ok` state, and the largest position and velocity differences both
    /// exceed their tolerances:
    /// the crate returns a wrong state, not an error.
    WrongStates,
}

/// Deferred, with the open item each depends on (ADR-0023 amendment of 2026-12-30) and what the
/// crate returns for it today.
const DEFERRED: [(u32, &str, Today); 5] = [
    (
        22312, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "perigee below 98 km; error trap ('modified eccentricity too low') and decay thresholds unsettled",
        Today::StatesThenUnsettled { ok_rows: 22 },
    ),
    (
        28057, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "very low eccentricity (8.84e-5): the low-eccentricity drag guard (terms, threshold) is unsettled",
        Today::WrongStates,
    ),
    (
        28350, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "perigee 98-156 km; error trap ('modified eccentricity too low') threshold unsettled",
        Today::StatesThenUnsettled { ok_rows: 9 },
    ),
    (
        28872, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "sub-orbital error-handling case: error and decay thresholds and codes unsettled",
        Today::RefusedAtInitialisation,
    ),
    (
        29141, // lint: allow-literal(catalogue numbers naming the phased scope, not physical values)
        "last stages of decay: decay threshold and error codes unsettled",
        Today::WrongStates,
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
    stop_min: f64,
    line1: String,
    line2: String,
}

fn cases() -> Vec<Case> {
    data_rows(&golden("sgp4-aiaa2006-tle.csv"))
        .into_iter()
        .map(|r| Case {
            satnum: r[1].parse().expect("satnum"),
            near_earth: r[3] == "true",
            stop_min: r[5].parse().expect("stop"),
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
    for (satnum, row_count) in IN_SCOPE {
        let case = cases
            .iter()
            .find(|c| c.satnum == satnum)
            .expect("case in the TLE table");
        assert!(case.near_earth, "{satnum} is registered near-Earth");
        let rows = &results[&satnum];
        assert_eq!(rows.len(), row_count, "{satnum}: Appendix E row count");
        let (dp, dv) = max_diffs(case, rows).unwrap_or_else(|e| panic!("{satnum}: {e}"));
        println!(
            "{satnum:05}: {} rows, max |dr| = {dp:.3e} km, max |dv| = {dv:.3e} km/s",
            rows.len()
        );
        for (kind, value) in [("POS", dp), ("VEL", dv)] {
            vectors
                .get(&vector_id(satnum, kind))
                .expect("registered vector")
                .check(value)
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

fn vector_id(satnum: u32, kind: &str) -> String {
    format!("SGP4-AIAA2006-{satnum:05}-{kind}-MAX-DIFF")
}

/// The phased scope is complete: in-scope and deferred cases together are exactly the registered
/// near-Earth cases, so no case is silently dropped. For each deferred case, what the crate
/// returns today is pinned (`Today`): the deferred cases are **not** refused, and two of them
/// (28057, 29141) return `Ok` states outside the tolerances. A change of behaviour fails this
/// test, so that the crate, ADR-0023 and the reading note are updated together.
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
        .map(|c| c.0)
        .chain(DEFERRED.iter().map(|d| d.0))
        .collect();
    listed.sort_unstable();
    let mut near_sorted = near.clone();
    near_sorted.sort_unstable();
    assert_eq!(listed, near_sorted);

    let results = results();
    let cases = cases();
    for (satnum, reason, today) in DEFERRED {
        let case = cases.iter().find(|c| c.satnum == satnum).expect("case");
        let rows = &results[&satnum];
        let tle = Tle::parse(&case.line1, &case.line2).expect("TLE");
        let sgp4 = match Sgp4::new(&tle) {
            Ok(s) => s,
            Err(e) => {
                println!("{satnum:05}: OUT OF SCOPE ({reason}); today: {e}");
                assert_eq!(today, Today::RefusedAtInitialisation, "{satnum}: {e}");
                assert_eq!(e.code(), "FA-E1804", "{satnum}");
                continue;
            }
        };
        let outcomes: Vec<_> = rows.iter().map(|(t, _, _)| sgp4.propagate(*t)).collect();
        let ok_rows = outcomes.iter().take_while(|o| o.is_ok()).count();
        let (mut dp, mut dv) = (0.0_f64, 0.0_f64);
        for ((_, p, v), o) in rows.iter().zip(&outcomes).take(ok_rows) {
            let s = o.as_ref().expect("ok prefix");
            for k in 0..3 {
                dp = dp.max((s.position_km[k] - p[k]).abs());
                dv = dv.max((s.velocity_km_s[k] - v[k]).abs());
            }
        }
        println!(
            "{satnum:05}: OUT OF SCOPE ({reason}); today: {ok_rows} of {} rows Ok, \
             max |dr| = {dp:.3e} km, max |dv| = {dv:.3e} km/s over them; {:?}",
            rows.len(),
            outcomes.iter().find_map(|o| o.as_ref().err())
        );
        for o in outcomes.iter().skip(ok_rows) {
            let code = o
                .as_ref()
                .map_or_else(ferroastro_sgp4::Sgp4Error::code, |_| "Ok");
            assert_eq!(
                code, "FA-E1804",
                "{satnum}: every row after the first error"
            );
        }
        let within = |kind: &str, value: f64| {
            vectors
                .get(&vector_id(satnum, kind))
                .expect("registered vector")
                .check(value)
                .is_ok()
        };
        match today {
            Today::RefusedAtInitialisation => panic!("{satnum}: initialised, expected FA-E1804"),
            Today::StatesThenUnsettled { ok_rows: expected } => {
                assert_eq!(ok_rows, expected, "{satnum}: rows before FA-E1804");
                assert!(ok_rows < rows.len(), "{satnum}: no row returned FA-E1804");
                assert!(
                    within("POS", dp) && within("VEL", dv),
                    "{satnum}: {dp} km, {dv} km/s"
                );
            }
            Today::WrongStates => {
                assert_eq!(ok_rows, rows.len(), "{satnum}: every row returns Ok");
                assert!(!within("POS", dp), "{satnum}: {dp} km is within tolerance");
                assert!(
                    !within("VEL", dv),
                    "{satnum}: {dv} km/s is within tolerance"
                );
            }
        }
    }
}

/// 29141 ("last stages of decay"): the printed rows stop at 420 min of a requested 440 min. At
/// 440 min the crate still returns `Ok`, with the position below the Earth's equatorial radius.
/// There is no decay check (its threshold is an open item); this test pins that gap.
///
/// Verifies: CLK-007
#[test]
fn decaying_case_29141_is_not_refused_below_the_surface() {
    let satnum = 29141; // lint: allow-literal(catalogue number of the decaying case, not a physical value)
    let case = cases()
        .into_iter()
        .find(|c| c.satnum == satnum)
        .expect("case");
    let last_printed = results()[&satnum].last().expect("rows").0;
    assert!(case.stop_min > last_printed);
    let sgp4 = Sgp4::new(&Tle::parse(&case.line1, &case.line2).expect("TLE")).expect("initialises");
    let s = sgp4
        .propagate(case.stop_min)
        .expect("Ok today: no decay check");
    let r_km = s.position_km.iter().map(|x| x * x).sum::<f64>().sqrt();
    println!(
        "{satnum}: |r| = {r_km:.3} km at {} min; equatorial radius {XKMPER_KM} km",
        case.stop_min
    );
    assert!(r_km < XKMPER_KM, "{r_km} km");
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
