// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! `DateComponents::from_j2000_day` over the `i32` offsets (PORTING.md, "Unreachable variants").
//!
//! The claim under test: for every `i32` offset, `from_j2000_day` returns a date that exists
//! (`DateComponents::new` accepts its fields and gives the same date back), that converts back to
//! the same offset, and whose `mjd`, `day_of_week`, `month_enum`, `to_text` and `compare` are all
//! `Ok`. So `RefsysError::IndexOutOfBounds` (FA-E1712) is never returned from these calls. The
//! PR-tier test shows this for its sample only; the nightly test shows it for every offset.
//!
//! Two tests: a sample of about 2^24 offsets (every 256th offset, each extreme and the
//! calendar switch points) runs in the PR tier; the full sweep of all 2^32 offsets is
//! `#[ignore]`d and runs in the nightly tier:
//! `cargo nextest run -p ferroastro-refsys --cargo-profile release --profile nightly --run-ignored only`.
//! No expected value comes from the code under test: the checks are round trips and `Ok`ness.

#![allow(
    clippy::panic,
    clippy::expect_used,
    reason = "a property failure is a test failure with the offending offset in its message"
)]

use ferroastro_refsys::time::DateComponents;
use std::cmp::Ordering;
use std::thread;

/// Check one offset; `Err` names the first property that fails.
fn check(offset: i32) -> Result<(), String> {
    let d = DateComponents::from_j2000_day(offset).map_err(|e| format!("from_j2000_day: {e:?}"))?;
    let back = d.j2000_day().map_err(|e| format!("j2000_day: {e:?}"))?;
    if back != offset {
        return Err(format!("converts back to {back}"));
    }
    let rebuilt = DateComponents::new(d.year(), d.month(), d.day())
        .map_err(|e| format!("new({}, {}, {}): {e:?}", d.year(), d.month(), d.day()))?;
    if rebuilt != d {
        return Err("new gives another date".to_owned());
    }
    d.mjd().map_err(|e| format!("mjd: {e:?}"))?;
    let dow = d.day_of_week().map_err(|e| format!("day_of_week: {e:?}"))?;
    if !(1..=7).contains(&dow) {
        return Err(format!("day_of_week {dow}"));
    }
    d.month_enum().map_err(|e| format!("month_enum: {e:?}"))?;
    d.to_text().map_err(|e| format!("to_text: {e:?}"))?;
    if d.compare(d).map_err(|e| format!("compare: {e:?}"))? != Ordering::Equal {
        return Err("compare with itself is not Equal".to_owned());
    }
    Ok(())
}

/// Check `lo..=hi` (as `i64`, so that the range may end at `i32::MAX`); the first failure.
fn check_range(lo: i64, hi: i64, step: usize) -> Option<(i32, String)> {
    (lo..=hi).step_by(step).find_map(|o| {
        let offset = i32::try_from(o).expect("offset in i32");
        check(offset).err().map(|e| (offset, e))
    })
}

/// Split `i32::MIN..=i32::MAX` over the available threads, each stepping by `step`.
fn sweep(step: usize) {
    let threads = thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
    let span = (1_i64 << 32) / i64::try_from(threads).expect("thread count");
    // round each chunk to a multiple of the step, so the union is the same strided set
    let span = span - span % i64::try_from(step).expect("step");
    let failures: Vec<(i32, String)> = thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|k| {
                let lo = i64::from(i32::MIN) + span * i64::try_from(k).expect("k");
                let hi = if k + 1 == threads {
                    i64::from(i32::MAX)
                } else {
                    lo + span - 1
                };
                s.spawn(move || check_range(lo, hi, step))
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().expect("sweep thread"))
            .collect()
    });
    assert!(failures.is_empty(), "failing offsets: {failures:?}");
}

/// Verifies: ORK-007
#[test]
fn from_j2000_day_sampled_offsets_are_valid_dates() {
    // the extremes, the calendar switch points of from_j2000_day and their neighbours
    for centre in [
        i32::MIN,
        i32::MAX,
        0,
        // first Gregorian day and first day of year 1 (the Julian/proleptic switch)
        DateComponents::new(1582, 10, 15) // lint: allow-literal(first Gregorian date, a calendar fact)
            .and_then(DateComponents::j2000_day)
            .expect("1582-10-15"),
        DateComponents::new(1, 1, 1)
            .and_then(DateComponents::j2000_day)
            .expect("0001-01-01"),
        DateComponents::MIN_EPOCH.j2000_day().expect("MIN_EPOCH"),
        DateComponents::MAX_EPOCH.j2000_day().expect("MAX_EPOCH"),
    ] {
        let lo = i64::from(centre)
            .saturating_sub(800)
            .max(i64::from(i32::MIN));
        let hi = i64::from(centre)
            .saturating_add(800)
            .min(i64::from(i32::MAX));
        if let Some((offset, e)) = check_range(lo, hi, 1) {
            panic!("offset {offset}: {e}");
        }
    }
    sweep(256);
}

/// Verifies: ORK-007
#[test]
#[ignore = "nightly: all 2^32 i32 offsets; cargo nextest run -p ferroastro-refsys --cargo-profile release --profile nightly --run-ignored only"]
fn nightly_from_j2000_day_every_i32_offset_is_a_valid_date() {
    sweep(1);
}
