// SPDX-FileCopyrightText: Copyright 2002-2026 CS GROUP
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Port of Orekit 14.0 `src/main/java/org/orekit/time/DateComponents.java`.
//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.
//!
//! A calendar date (year, month, day) with Orekit's astronomical conventions: a year zero, the
//! proleptic Julian calendar up to 0000-12-31, the Julian calendar from 0001-01-01 to
//! 1582-10-04 and the Gregorian calendar from 1582-10-15. Day counts are 32-bit and wrap around
//! as Java's `int` does at the extreme epochs ([`DateComponents::MAX_EPOCH`],
//! [`DateComponents::MIN_EPOCH`]).

use crate::RefsysError;
use crate::fast_long_formatter::FastLongFormatter;
use crate::time::Month;
use core::cmp::Ordering;

/// J2000 day of MJD 0 offset: `MJD = 51544 + J2000 day`.
const MJD_TO_J2000: i32 = 51_544;
const PADDED_FOUR_DIGITS_INTEGER: FastLongFormatter = FastLongFormatter::new(4, true, false);
const PADDED_TWO_DIGITS_INTEGER: FastLongFormatter = FastLongFormatter::new(2, true, true);

/// A calendar date.
///
/// Equality compares the three fields (Orekit `equals`); [`DateComponents::compare`] orders by
/// J2000 day (Orekit `compareTo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DateComponents {
    year: i32,
    month: i32,
    day: i32,
}

/// The year factories of Orekit, selected by date.
#[derive(Clone, Copy)]
enum YearFactory {
    ProlepticJulian,
    Julian,
    Gregorian,
}

impl YearFactory {
    // The (int) casts of long quotients are Java's truncating narrowing conversions.
    #[allow(clippy::cast_possible_truncation)]
    fn year(self, j2000_day: i32) -> i32 {
        let d = i64::from(j2000_day);
        match self {
            Self::ProlepticJulian => {
                (((-4_i64).wrapping_mul(d) - 2_920_488) / 1461).wrapping_neg() as i32
            }
            Self::Julian => ((4 * d + 2_921_948) / 1461) as i32,
            Self::Gregorian => {
                // estimate, one unit too high on 240 days of the 400-year cycle
                let mut year = ((400 * d + 292_194_288) / 146_097) as i32;
                if j2000_day <= self.last_j2000_day_of_year(year.wrapping_sub(1)) {
                    year = year.wrapping_sub(1);
                }
                year
            }
        }
    }

    fn last_j2000_day_of_year(self, year: i32) -> i32 {
        match self {
            Self::ProlepticJulian => 365_i32
                .wrapping_mul(year)
                .wrapping_add(year.wrapping_add(1) / 4)
                .wrapping_sub(730_123),
            Self::Julian => 365_i32
                .wrapping_mul(year)
                .wrapping_add(year / 4)
                .wrapping_sub(730_122),
            Self::Gregorian => 365_i32
                .wrapping_mul(year)
                .wrapping_add(year / 4)
                .wrapping_sub(year / 100)
                .wrapping_add(year / 400)
                .wrapping_sub(730_120),
        }
    }

    fn is_leap(self, year: i32) -> bool {
        match self {
            Self::ProlepticJulian | Self::Julian => year % 4 == 0,
            Self::Gregorian => year % 4 == 0 && (year % 400 == 0 || year % 100 != 0),
        }
    }
}

/// Day of year at the end of the previous month, by month index (0 and 1 are both 0).
const LEAP_PREVIOUS_MONTH_END_DAY: [i32; 13] =
    [0, 0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335];
const COMMON_PREVIOUS_MONTH_END_DAY: [i32; 13] =
    [0, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

/// The month/day factories of Orekit, for leap and common years.
#[derive(Clone, Copy)]
enum MonthDayFactory {
    Leap,
    Common,
}

impl MonthDayFactory {
    fn table(self) -> &'static [i32; 13] {
        match self {
            Self::Leap => &LEAP_PREVIOUS_MONTH_END_DAY,
            Self::Common => &COMMON_PREVIOUS_MONTH_END_DAY,
        }
    }

    fn month(self, day_in_year: i32) -> i32 {
        let k = match self {
            Self::Leap => 313,
            Self::Common => 323,
        };
        if day_in_year < 32 {
            1
        } else {
            10_i32.wrapping_mul(day_in_year).wrapping_add(k) / 306
        }
    }

    /// The table entry, or Java's `ArrayIndexOutOfBoundsException`.
    fn previous_month_end(self, month: i32) -> Result<i32, RefsysError> {
        usize::try_from(month)
            .ok()
            .and_then(|i| self.table().get(i).copied())
            .ok_or(RefsysError::IndexOutOfBounds)
    }

    fn day(self, day_in_year: i32, month: i32) -> Result<i32, RefsysError> {
        Ok(day_in_year.wrapping_sub(self.previous_month_end(month)?))
    }

    fn day_in_year(self, month: i32, day: i32) -> Result<i32, RefsysError> {
        Ok(day.wrapping_add(self.previous_month_end(month)?))
    }
}

const fn md_factory(y: YearFactory, year: i32) -> MonthDayFactory {
    let leap = match y {
        YearFactory::ProlepticJulian | YearFactory::Julian => year % 4 == 0,
        YearFactory::Gregorian => year % 4 == 0 && (year % 400 == 0 || year % 100 != 0),
    };
    if leap {
        MonthDayFactory::Leap
    } else {
        MonthDayFactory::Common
    }
}

impl DateComponents {
    /// −4712-01-01, the origin of Julian day numbers.
    pub const JULIAN_EPOCH: Self = Self::raw(-4712, 1, 1);
    /// 1858-11-17, the origin of modified Julian days.
    pub const MODIFIED_JULIAN_EPOCH: Self = Self::raw(1858, 11, 17);
    /// 1950-01-01.
    pub const FIFTIES_EPOCH: Self = Self::raw(1950, 1, 1);
    /// 1958-01-01, the CCSDS epoch.
    pub const CCSDS_EPOCH: Self = Self::raw(1958, 1, 1);
    /// 1999-08-22, the Galileo epoch.
    pub const GALILEO_EPOCH: Self = Self::raw(1999, 8, 22);
    /// 1980-01-06, the GPS epoch.
    pub const GPS_EPOCH: Self = Self::raw(1980, 1, 6);
    /// 1980-01-06, the QZSS epoch.
    pub const QZSS_EPOCH: Self = Self::raw(1980, 1, 6);
    /// 1999-08-22, the `NavIC` epoch.
    pub const NAVIC_EPOCH: Self = Self::raw(1999, 8, 22);
    /// 2006-01-01, the `BeiDou` epoch.
    pub const BEIDOU_EPOCH: Self = Self::raw(2006, 1, 1);
    /// 1996-01-01, the GLONASS epoch.
    pub const GLONASS_EPOCH: Self = Self::raw(1996, 1, 1);
    /// 2000-01-01, the J2000 epoch.
    pub const J2000_EPOCH: Self = Self::raw(2000, 1, 1);
    /// 1970-01-01, the Java and Unix epoch.
    pub const JAVA_EPOCH: Self = Self::raw(1970, 1, 1);
    /// The date of J2000 day `i32::MAX` (Orekit `MAX_EPOCH`).
    pub const MAX_EPOCH: Self = Self::raw(5_881_610, 7, 11);
    /// The date of J2000 day `i32::MIN` (Orekit `MIN_EPOCH`).
    pub const MIN_EPOCH: Self = Self::raw(-5_877_490, 3, 3);
    /// Offset between Julian dates and modified Julian dates.
    pub const JD_TO_MJD: f64 = 2_400_000.5;

    const fn raw(year: i32, month: i32, day: i32) -> Self {
        Self { year, month, day }
    }

    /// The date with these fields.
    ///
    /// # Errors
    /// [`RefsysError::NonExistentMonth`] for a month outside 1..=12;
    /// [`RefsysError::NonExistentYearMonthDay`] when the day does not exist in that month (or
    /// falls in the ten days dropped in October 1582).
    pub fn new(year: i32, month: i32, day: i32) -> Result<Self, RefsysError> {
        if !(1..=12).contains(&month) {
            return Err(RefsysError::NonExistentMonth);
        }
        let trusted = Self::raw(year, month, day);
        let check = Self::from_j2000_day(trusted.j2000_day()?)?;
        if check != trusted {
            return Err(RefsysError::NonExistentYearMonthDay);
        }
        Ok(trusted)
    }

    /// The date with these fields, the month given as [`Month`].
    ///
    /// # Errors
    /// As [`DateComponents::new`].
    pub fn from_month(year: i32, month: Month, day: i32) -> Result<Self, RefsysError> {
        Self::new(year, month.number(), day)
    }

    /// The `day_number`-th day of `year` (1 for January 1st).
    ///
    /// # Errors
    /// [`RefsysError::NonExistentDayNumberInYear`] when the year has no such day; the errors of
    /// [`DateComponents::new`] for December 31st of the previous year.
    pub fn from_year_day(year: i32, day_number: i32) -> Result<Self, RefsysError> {
        let base = Self::new(year.wrapping_sub(1), 12, 31)?.j2000_day()?;
        let d = Self::from_j2000_day(base.wrapping_add(day_number))?;
        if day_number != d.day_of_year()? {
            return Err(RefsysError::NonExistentDayNumberInYear);
        }
        Ok(d)
    }

    /// The date `offset` days after 2000-01-01 (Orekit `DateComponents(int)`).
    ///
    /// # Errors
    /// Never in practice: [`RefsysError::IndexOutOfBounds`] mirrors Java's array bound check, and
    /// an exhaustive scan of every `i32` offset found that it never occurs.
    pub fn from_j2000_day(offset: i32) -> Result<Self, RefsysError> {
        let y_factory = if offset < -152_384 {
            if offset > -730_122 {
                YearFactory::Julian
            } else {
                YearFactory::ProlepticJulian
            }
        } else {
            YearFactory::Gregorian
        };
        let year = y_factory.year(offset);
        let day_in_year =
            offset.wrapping_sub(y_factory.last_j2000_day_of_year(year.wrapping_sub(1)));
        let md = if y_factory.is_leap(year) {
            MonthDayFactory::Leap
        } else {
            MonthDayFactory::Common
        };
        let month = md.month(day_in_year);
        let day = md.day(day_in_year, month)?;
        Ok(Self::raw(year, month, day))
    }

    /// The date `offset` days after `epoch`.
    ///
    /// # Errors
    /// As [`DateComponents::from_j2000_day`].
    pub fn from_epoch_offset(epoch: Self, offset: i32) -> Result<Self, RefsysError> {
        Self::from_j2000_day(epoch.j2000_day()?.wrapping_add(offset))
    }

    /// The date of an ISO-8601 week date: week-numbering year, week 1 to 53, day 1 (Monday) to 7.
    ///
    /// # Errors
    /// [`RefsysError::NonExistentWeekDate`] when the week or day does not exist; the errors of
    /// [`DateComponents::new`] for January 1st of `w_year`.
    pub fn from_week_components(
        w_year: i32,
        week: i32,
        day_of_week: i32,
    ) -> Result<Self, RefsysError> {
        let first_week_monday = Self::from_j2000_day(first_week_monday(w_year)?)?;
        let d = Self::from_epoch_offset(
            first_week_monday,
            7_i32
                .wrapping_mul(week)
                .wrapping_add(day_of_week)
                .wrapping_sub(8),
        )?;
        if week != d.calendar_week()? || day_of_week != d.day_of_week()? {
            return Err(RefsysError::NonExistentWeekDate);
        }
        Ok(d)
    }

    /// Parses a calendar date (`YYYY-MM-DD` or `YYYYMMDD`), an ordinal date (`YYYY-DDD` or
    /// `YYYYDDD`) or a week date (`YYYY-Www-D` or `YYYYWwwD`); with dashes the year may have any
    /// number of digits and a minus sign, without them exactly four and an optional minus.
    ///
    /// # Errors
    /// [`RefsysError::NonExistentDate`] when the text has none of these forms;
    /// [`RefsysError::NumberFormat`] when the year does not fit in 32 bits; the errors of the
    /// matching constructor.
    pub fn parse(s: &str) -> Result<Self, RefsysError> {
        let b = s.as_bytes();
        // calendar date with dashes, then without
        if let Some((y, [m1, m2, b'-', d1, d2])) = split_signed_any(b) {
            if all_digits(&[*m1, *m2, *d1, *d2]) {
                return Self::new(parse_group(y)?, two(*m1, *m2), two(*d1, *d2));
            }
        }
        if let Some((y, rest @ [m1, m2, d1, d2])) = split_signed_4(b) {
            if all_digits(rest) {
                return Self::new(parse_group(y)?, two(*m1, *m2), two(*d1, *d2));
            }
        }
        // ordinal date with dashes, then without
        if let Some((y, rest @ [a, c, d])) = split_signed_any(b) {
            if all_digits(rest) {
                return Self::from_year_day(parse_group(y)?, three(*a, *c, *d));
            }
        }
        if let Some((y, rest @ [a, c, d])) = split_signed_4(b) {
            if all_digits(rest) {
                return Self::from_year_day(parse_group(y)?, three(*a, *c, *d));
            }
        }
        // week date with dashes, then without
        if let Some((y, [b'W', w1, w2, b'-', d])) = split_signed_any(b) {
            if all_digits(&[*w1, *w2, *d]) {
                return Self::from_week_components(parse_group(y)?, two(*w1, *w2), one(*d));
            }
        }
        if let Some((y, [b'W', w1, w2, d])) = split_signed_4(b) {
            if all_digits(&[*w1, *w2, *d]) {
                return Self::from_week_components(parse_group(y)?, two(*w1, *w2), one(*d));
            }
        }
        Err(RefsysError::NonExistentDate)
    }

    /// The year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The month number, 1 to 12.
    #[must_use]
    pub const fn month(self) -> i32 {
        self.month
    }

    /// The month as [`Month`].
    ///
    /// # Errors
    /// Never for a constructed date (its month is in 1..=12).
    pub fn month_enum(self) -> Result<Month, RefsysError> {
        Month::from_number(self.month)
    }

    /// The day of the month.
    #[must_use]
    pub const fn day(self) -> i32 {
        self.day
    }

    /// Days since 2000-01-01 (wrapping as Java's `int`).
    ///
    /// # Errors
    /// Never for a constructed date; [`RefsysError::IndexOutOfBounds`] mirrors Java's array
    /// check for completeness.
    pub fn j2000_day(self) -> Result<i32, RefsysError> {
        let mut y_factory = YearFactory::Gregorian;
        if self.year < 1583 {
            if self.year < 1 {
                y_factory = YearFactory::ProlepticJulian;
            } else if self.year < 1582 || self.month < 10 || self.month < 11 && self.day < 5 {
                y_factory = YearFactory::Julian;
            }
        }
        let md = md_factory(y_factory, self.year);
        Ok(y_factory
            .last_j2000_day_of_year(self.year.wrapping_sub(1))
            .wrapping_add(md.day_in_year(self.month, self.day)?))
    }

    /// The modified Julian day (wrapping as Java's `int`).
    ///
    /// # Errors
    /// As [`DateComponents::j2000_day`].
    pub fn mjd(self) -> Result<i32, RefsysError> {
        Ok(MJD_TO_J2000.wrapping_add(self.j2000_day()?))
    }

    /// The ISO-8601 week number (1 to 53).
    ///
    /// # Errors
    /// The errors of [`DateComponents::new`] for January 1st of the neighbouring years.
    pub fn calendar_week(self) -> Result<i32, RefsysError> {
        let first = first_week_monday(self.year)?;
        let mut days_since_first_monday = self.j2000_day()?.wrapping_sub(first);
        if days_since_first_monday < 0 {
            // still in a week of the previous year
            days_since_first_monday = days_since_first_monday
                .wrapping_add(first.wrapping_sub(first_week_monday(self.year.wrapping_sub(1))?));
        } else if days_since_first_monday > 363 {
            // up to three days at the end of the year may belong to week 1 of the next year
            let week_year_length =
                first_week_monday(self.year.wrapping_add(1))?.wrapping_sub(first);
            if days_since_first_monday >= week_year_length {
                days_since_first_monday = days_since_first_monday.wrapping_sub(week_year_length);
            }
        }
        Ok(1 + days_since_first_monday / 7)
    }

    /// The day of the week, 1 (Monday) to 7 (Sunday).
    ///
    /// # Errors
    /// As [`DateComponents::j2000_day`].
    pub fn day_of_week(self) -> Result<i32, RefsysError> {
        let dow = self.j2000_day()?.wrapping_add(6) % 7;
        Ok(if dow < 1 { dow + 7 } else { dow })
    }

    /// The day of the year, 1 to 366.
    ///
    /// # Errors
    /// The errors of [`DateComponents::new`] for December 31st of the previous year.
    pub fn day_of_year(self) -> Result<i32, RefsysError> {
        Ok(self
            .j2000_day()?
            .wrapping_sub(Self::new(self.year.wrapping_sub(1), 12, 31)?.j2000_day()?))
    }

    /// The text of Orekit `toString`: `YYYY-MM-DD`, the year zero-padded to four characters
    /// (a minus sign included).
    ///
    /// # Errors
    /// Never for a constructed date: month and day have at most two digits.
    pub fn to_text(self) -> Result<String, RefsysError> {
        let mut out = String::new();
        PADDED_FOUR_DIGITS_INTEGER.append_to(&mut out, i64::from(self.year))?;
        out.push('-');
        PADDED_TWO_DIGITS_INTEGER.append_to(&mut out, i64::from(self.month))?;
        out.push('-');
        PADDED_TWO_DIGITS_INTEGER.append_to(&mut out, i64::from(self.day))?;
        Ok(out)
    }

    /// The order of Orekit `compareTo`: by J2000 day.
    ///
    /// # Errors
    /// As [`DateComponents::j2000_day`].
    pub fn compare(self, other: Self) -> Result<Ordering, RefsysError> {
        Ok(self.j2000_day()?.cmp(&other.j2000_day()?))
    }
}

/// J2000 day of the Monday that starts ISO week 1 of `year`.
fn first_week_monday(year: i32) -> Result<i32, RefsysError> {
    let year_first = DateComponents::new(year, 1, 1)?.j2000_day()?;
    let offset_to_monday = 4 - year_first.wrapping_add(2) % 7;
    Ok(year_first
        .wrapping_add(offset_to_monday)
        .wrapping_add(if offset_to_monday > 3 { -7 } else { 0 }))
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn all_digits(s: &[u8]) -> bool {
    s.iter().copied().all(is_digit)
}

fn one(a: u8) -> i32 {
    i32::from(a - b'0')
}

fn two(a: u8, b: u8) -> i32 {
    10 * one(a) + one(b)
}

fn three(a: u8, b: u8, c: u8) -> i32 {
    100 * one(a) + two(b, c)
}

/// Splits `-?\d+-` (the year with dashes) from the rest, at the first dash after the digits.
fn split_signed_any(b: &[u8]) -> Option<(&[u8], &[u8])> {
    let start = usize::from(b.first() == Some(&b'-'));
    let digits = b
        .get(start..)?
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .count();
    if digits == 0 {
        return None;
    }
    let end = start + digits;
    if b.get(end) != Some(&b'-') {
        return None;
    }
    Some((b.get(..end)?, b.get(end + 1..)?))
}

/// Splits `-?\d\d\d\d` (the four-digit year without dashes) from the rest.
fn split_signed_4(b: &[u8]) -> Option<(&[u8], &[u8])> {
    let start = usize::from(b.first() == Some(&b'-'));
    let end = start + 4;
    let year = b.get(start..end)?;
    if !all_digits(year) {
        return None;
    }
    Some((b.get(..end)?, b.get(end..)?))
}

/// Java's `Integer.parseInt` on a regex group of ASCII digits with an optional minus sign.
fn parse_group(g: &[u8]) -> Result<i32, RefsysError> {
    // the group matched the regex, so it is ASCII
    java_parse_int(core::str::from_utf8(g).map_err(|_| RefsysError::NumberFormat)?)
}

/// Java's `Integer.parseInt(String)` for ASCII digits: an optional sign and at least one digit,
/// refusing values outside `i32`.
pub(crate) fn java_parse_int(s: &str) -> Result<i32, RefsysError> {
    let b = s.as_bytes();
    let (negative, digits) = match b.first() {
        Some(b'-') => (true, b.get(1..).unwrap_or_default()),
        Some(b'+') => (false, b.get(1..).unwrap_or_default()),
        _ => (false, b),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return Err(RefsysError::NumberFormat);
    }
    let mut v: i64 = 0;
    for &c in digits {
        v = v * 10 + i64::from(c - b'0');
        if v > i64::from(i32::MAX) + 1 {
            return Err(RefsysError::NumberFormat);
        }
    }
    let v = if negative { -v } else { v };
    i32::try_from(v).map_err(|_| RefsysError::NumberFormat)
}

impl core::fmt::Display for DateComponents {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.to_text() {
            Ok(t) => f.write_str(&t),
            Err(_) => Err(core::fmt::Error),
        }
    }
}
