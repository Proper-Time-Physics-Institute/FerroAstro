// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Errors of `ferroastro-refsys`, codes `FA-E1700`–`FA-E1799` (ADR-0021 §10).
//!
//! Each variant stands for one upstream message (or Java exception) that the crate can raise;
//! [`RefsysError::java_kind`] names it, so the corpus tests compare error kinds with the oracle
//! (ADR-0021 §5: the kind must match, the message text need not).

use core::fmt;

/// An error of a `ferroastro-refsys` operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RefsysError {
    /// `FA-E1700`: a string could not be parsed (Orekit `CANNOT_PARSE_DATA`).
    CannotParseData,
    /// `FA-E1701`: a factor must be non-negative (Orekit `NOT_POSITIVE`).
    NotPositive,
    /// `FA-E1702`: a divisor must be strictly positive (Orekit `NOT_STRICTLY_POSITIVE`).
    NotStrictlyPositive,
    /// `FA-E1703`: a product overflowed 64 bits (Hipparchus `OVERFLOW_IN_MULTIPLICATION`).
    OverflowInMultiplication,
    /// `FA-E1704`: a month number outside 1..=12 (Orekit `NON_EXISTENT_MONTH`).
    NonExistentMonth,
    /// `FA-E1705`: year, month and day do not form a date (Orekit `NON_EXISTENT_YEAR_MONTH_DAY`).
    NonExistentYearMonthDay,
    /// `FA-E1706`: no such day number in that year (Orekit `NON_EXISTENT_DAY_NUMBER_IN_YEAR`).
    NonExistentDayNumberInYear,
    /// `FA-E1707`: no such week date (Orekit `NON_EXISTENT_WEEK_DATE`).
    NonExistentWeekDate,
    /// `FA-E1708`: a string is not a date in any accepted form (Orekit `NON_EXISTENT_DATE`).
    NonExistentDate,
    /// `FA-E1709`: an unknown month name or number (Orekit `UNKNOWN_MONTH`).
    UnknownMonth,
    /// `FA-E1710`: a decimal integer field does not fit (Java `NumberFormatException`).
    NumberFormat,
    /// `FA-E1711`: a formatted value exceeds its field width (Orekit `WIDTH_EXCEEDED`). Not reachable
    /// from the public API: every formatted field fits its width.
    WidthExceeded,
    /// `FA-E1712`: an index out of its table, where Java throws
    /// `ArrayIndexOutOfBoundsException`. Kept so that no table index can panic; an exhaustive
    /// scan of every `i32` J2000 day (2026-12-26) found that it never occurs.
    IndexOutOfBounds,
}

impl RefsysError {
    /// The stable `FA-Exxxx` code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::CannotParseData => "FA-E1700",
            Self::NotPositive => "FA-E1701",
            Self::NotStrictlyPositive => "FA-E1702",
            Self::OverflowInMultiplication => "FA-E1703",
            Self::NonExistentMonth => "FA-E1704",
            Self::NonExistentYearMonthDay => "FA-E1705",
            Self::NonExistentDayNumberInYear => "FA-E1706",
            Self::NonExistentWeekDate => "FA-E1707",
            Self::NonExistentDate => "FA-E1708",
            Self::UnknownMonth => "FA-E1709",
            Self::NumberFormat => "FA-E1710",
            Self::WidthExceeded => "FA-E1711",
            Self::IndexOutOfBounds => "FA-E1712",
        }
    }

    /// The name of the Orekit or Hipparchus message, or of the Java exception class, that the
    /// oracle reports for this error (the corpus `err:` field).
    #[must_use]
    pub const fn java_kind(self) -> &'static str {
        match self {
            Self::CannotParseData => "CANNOT_PARSE_DATA",
            Self::NotPositive => "NOT_POSITIVE",
            Self::NotStrictlyPositive => "NOT_STRICTLY_POSITIVE",
            Self::OverflowInMultiplication => "OVERFLOW_IN_MULTIPLICATION",
            Self::NonExistentMonth => "NON_EXISTENT_MONTH",
            Self::NonExistentYearMonthDay => "NON_EXISTENT_YEAR_MONTH_DAY",
            Self::NonExistentDayNumberInYear => "NON_EXISTENT_DAY_NUMBER_IN_YEAR",
            Self::NonExistentWeekDate => "NON_EXISTENT_WEEK_DATE",
            Self::NonExistentDate => "NON_EXISTENT_DATE",
            Self::UnknownMonth => "UNKNOWN_MONTH",
            Self::NumberFormat => "NumberFormatException",
            Self::WidthExceeded => "WIDTH_EXCEEDED",
            Self::IndexOutOfBounds => "ArrayIndexOutOfBoundsException",
        }
    }
}

impl fmt::Display for RefsysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.java_kind())
    }
}

impl std::error::Error for RefsysError {}
