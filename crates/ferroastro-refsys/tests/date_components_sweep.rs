// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! `DateComponents::from_j2000_day` over the `i32` offsets (PORTING.md, "Unreachable variants").
//!
//! The claim under test: for every `i32` offset, `from_j2000_day` returns the date that the
//! calendar rules below give for that offset, so the date exists. Its `j2000_day` converts back to
//! the same offset, and its `mjd`, `day_of_week`, `month_enum`, `to_text` and `compare` are all
//! `Ok`. So `RefsysError::IndexOutOfBounds` (FA-E1712) is never returned from these calls. The
//! PR-tier test shows this for its sample only; the nightly test shows it for every offset.
//!
//! The calendar rules are written out in this file, independently of the code under test, as
//! Orekit's `DateComponents` defines them: astronomical year numbering (year 0 exists, year -1
//! precedes it); the Julian calendar up to 1582-10-04, the Gregorian calendar from 1582-10-15 (the
//! next day), proleptically in both directions; month lengths 31, 28 or 29, 31, 30, 31, 30, 31,
//! 31, 30, 31, 30, 31; a Julian year is leap when divisible by 4, a Gregorian year when divisible
//! by 4 and not by 100 unless by 400; and offset 0 is 2000-01-01. For each offset the test checks
//! that the month and day exist under those rules (day 1 to the month length, not 1582-10-05 to
//! 1582-10-14) and that the day count of the date under those rules is the offset. The day count
//! is a sum of whole years, months and days, so a date that exists and has the right count is the
//! right date.
//!
//! Two tests: a sample of about 2^24 offsets (every 256th offset, each extreme and the
//! calendar switch points) runs in the PR tier; the full sweep of all 2^32 offsets is
//! `#[ignore]`d and runs in the nightly tier:
//! `cargo nextest run -p ferroastro-refsys --cargo-profile release --profile nightly --run-ignored only`.
//! Nothing runs the nightly tier on a schedule: long jobs are started by hand (the manual `long`
//! job in CI, or `tools/run_long_local.sh`), by the repository's policy for long tests.
//! No expected value comes from the code under test: the expected dates come from the rules above,
//! and the other checks are round trips and `Ok`ness.

#![allow(
    clippy::panic,
    clippy::expect_used,
    reason = "a property failure is a test failure with the offending offset in its message"
)]

use ferroastro_refsys::time::DateComponents;
use std::cmp::Ordering;
use std::thread;

/// The last Julian date before the 1582 switch (a calendar fact, Orekit `DateComponents`).
const LAST_JULIAN: (i64, i64, i64) = (1582, 10, 4); // lint: allow-literal(last Julian date, a calendar fact)
/// The first Gregorian date, the day after [`LAST_JULIAN`].
const FIRST_GREGORIAN: (i64, i64, i64) = (1582, 10, 15); // lint: allow-literal(first Gregorian date, a calendar fact)
/// The date of offset 0 (J2000 day 0), Gregorian.
const J2000: (i64, i64, i64) = (2000, 1, 1); // lint: allow-literal(the J2000 epoch date, a definition)

/// Whether `year` is a leap year in the Julian (`gregorian == false`) or Gregorian calendar.
const fn is_leap(year: i64, gregorian: bool) -> bool {
    if gregorian {
        year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
    } else {
        year.rem_euclid(4) == 0
    }
}

/// The number of days in `month` (1 to 12) of `year`.
const fn month_length(year: i64, month: i64, gregorian: bool) -> i64 {
    match month {
        2 if is_leap(year, gregorian) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from a fixed day of the calendar (the day before 1st January of year 1, in that same
/// calendar) to `year-month-day`, counting whole years, then whole months, then days.
fn day_count(year: i64, month: i64, day: i64, gregorian: bool) -> i64 {
    let y = year - 1;
    let leap_days = if gregorian {
        y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400)
    } else {
        y.div_euclid(4)
    };
    let months: i64 = (1..month).map(|m| month_length(year, m, gregorian)).sum();
    365 * y + leap_days + months + day
}

/// Whether `year-month-day` is on the Gregorian side of the 1582 switch (`Some(true)`), on the
/// Julian side (`Some(false)`), or in the ten dropped days (`None`).
fn calendar_of(year: i64, month: i64, day: i64) -> Option<bool> {
    let date = (year, month, day);
    if date <= LAST_JULIAN {
        Some(false)
    } else if date >= FIRST_GREGORIAN {
        Some(true)
    } else {
        None
    }
}

/// The offset from 2000-01-01 of `year-month-day` under the rules of the module documentation,
/// or `Err` when that date does not exist.
fn expected_j2000_day(year: i64, month: i64, day: i64) -> Result<i64, String> {
    if !(1..=12).contains(&month) {
        return Err(format!("month {month} does not exist"));
    }
    let gregorian = calendar_of(year, month, day)
        .ok_or_else(|| format!("{year}-{month}-{day} is one of the ten days dropped in 1582"))?;
    let length = month_length(year, month, gregorian);
    if !(1..=length).contains(&day) {
        return Err(format!(
            "day {day} does not exist in {year}-{month} ({length} days)"
        ));
    }
    // offset 0 is J2000 (Gregorian); FIRST_GREGORIAN is the day after LAST_JULIAN
    let count = |(y, m, d): (i64, i64, i64), gregorian| day_count(y, m, d, gregorian);
    let j2000 = count(J2000, true);
    Ok(if gregorian {
        day_count(year, month, day, true) - j2000
    } else {
        day_count(year, month, day, false) - count(LAST_JULIAN, false)
            + (count(FIRST_GREGORIAN, true) - j2000)
            - 1
    })
}

/// Check one offset; `Err` names the first property that fails.
fn check(offset: i32) -> Result<(), String> {
    let d = DateComponents::from_j2000_day(offset).map_err(|e| format!("from_j2000_day: {e:?}"))?;
    let expected = expected_j2000_day(d.year().into(), d.month().into(), d.day().into())
        .map_err(|e| format!("gives {d:?}, which does not exist: {e}"))?;
    if expected != i64::from(offset) {
        return Err(format!("gives {d:?}, which is offset {expected}"));
    }
    let back = d.j2000_day().map_err(|e| format!("j2000_day: {e:?}"))?;
    if back != offset {
        return Err(format!("converts back to {back}"));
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

/// The offset of a date that exists, under the rules of the module documentation.
fn expected_offset((year, month, day): (i64, i64, i64)) -> i32 {
    let offset = expected_j2000_day(year, month, day).expect("a date that exists");
    i32::try_from(offset).expect("offset in i32")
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
        expected_offset(FIRST_GREGORIAN),
        expected_offset((1, 1, 1)),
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

/// The full sweep. Nightly tier, but not scheduled: someone starts it by hand (manual CI `long`
/// job or `tools/run_long_local.sh`), as the repository's policy for long tests requires.
///
/// Verifies: ORK-007
#[test]
#[ignore = "nightly: all 2^32 i32 offsets; cargo nextest run -p ferroastro-refsys --cargo-profile release --profile nightly --run-ignored only"]
fn nightly_from_j2000_day_every_i32_offset_is_a_valid_date() {
    sweep(1);
}
