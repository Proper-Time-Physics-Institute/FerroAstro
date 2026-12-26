// SPDX-FileCopyrightText: Copyright 2002-2026 CS GROUP
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Port of Orekit 14.0 `src/main/java/org/orekit/time/Month.java`.
//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.
//!
//! The twelve months, their numbers and names, and parsing from a name, an abbreviation or a
//! number.

use crate::RefsysError;
use crate::time::date_components::java_parse_int;

/// A month of the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Month {
    /// January (1).
    January,
    /// February (2).
    February,
    /// March (3).
    March,
    /// April (4).
    April,
    /// May (5).
    May,
    /// June (6).
    June,
    /// July (7).
    July,
    /// August (8).
    August,
    /// September (9).
    September,
    /// October (10).
    October,
    /// November (11).
    November,
    /// December (12).
    December,
}

const ALL: [Month; 12] = [
    Month::January,
    Month::February,
    Month::March,
    Month::April,
    Month::May,
    Month::June,
    Month::July,
    Month::August,
    Month::September,
    Month::October,
    Month::November,
    Month::December,
];

const UPPER_NAMES: [&str; 12] = [
    "JANUARY",
    "FEBRUARY",
    "MARCH",
    "APRIL",
    "MAY",
    "JUNE",
    "JULY",
    "AUGUST",
    "SEPTEMBER",
    "OCTOBER",
    "NOVEMBER",
    "DECEMBER",
];

impl Month {
    fn index(self) -> usize {
        self as usize
    }

    /// The month number, 1 to 12.
    #[must_use]
    pub fn number(self) -> i32 {
        // index is at most 11, so the conversion is exact
        i32::try_from(self.index()).unwrap_or(0) + 1
    }

    /// The upper-case name, for example `"JANUARY"` (Orekit `getUpperCaseName`, the enum name).
    #[must_use]
    pub fn upper_case_name(self) -> &'static str {
        UPPER_NAMES.get(self.index()).copied().unwrap_or("")
    }

    /// The lower-case name, for example `"january"`.
    #[must_use]
    pub fn lower_case_name(self) -> String {
        self.upper_case_name().to_ascii_lowercase()
    }

    /// The capitalized name, for example `"January"`.
    #[must_use]
    pub fn capitalized_name(self) -> String {
        let lower = self.lower_case_name();
        let upper = self.upper_case_name();
        format!("{}{}", &upper[..1], &lower[1..])
    }

    /// The upper-case abbreviation, for example `"JAN"`.
    #[must_use]
    pub fn upper_case_abbreviation(self) -> &'static str {
        &self.upper_case_name()[..3]
    }

    /// The lower-case abbreviation, for example `"jan"`.
    #[must_use]
    pub fn lower_case_abbreviation(self) -> String {
        self.lower_case_name()[..3].to_owned()
    }

    /// The capitalized abbreviation, for example `"Jan"`.
    #[must_use]
    pub fn capitalized_abbreviation(self) -> String {
        self.capitalized_name()[..3].to_owned()
    }

    /// The month with this number.
    ///
    /// # Errors
    /// [`RefsysError::UnknownMonth`] (`FA-E1709`) outside 1..=12.
    pub fn from_number(number: i32) -> Result<Self, RefsysError> {
        number
            .checked_sub(1)
            .and_then(|i| usize::try_from(i).ok())
            .and_then(|i| ALL.get(i).copied())
            .ok_or(RefsysError::UnknownMonth)
    }

    /// Parses a month from its lower-case name or abbreviation, in any case and with surrounding
    /// blanks, or from its number.
    ///
    /// # Errors
    /// [`RefsysError::UnknownMonth`] (`FA-E1709`) when the text is neither.
    pub fn parse(s: &str) -> Result<Self, RefsysError> {
        let normalized = java_trim(s).to_lowercase();
        for m in ALL {
            if normalized == m.lower_case_name() || normalized == m.lower_case_abbreviation() {
                return Ok(m);
            }
        }
        match java_parse_int(&normalized) {
            Ok(n) => Self::from_number(n),
            Err(_) => Err(RefsysError::UnknownMonth),
        }
    }
}

/// Java's `String.trim()`: removes leading and trailing characters at or below U+0020.
fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}
