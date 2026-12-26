// SPDX-FileCopyrightText: Copyright 2022-2026 Luc Maisonobe
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Port of Orekit 14.0 `src/main/java/org/orekit/time/TimeOffset.java`.
//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.
//!
//! A duration as an integer number of seconds plus an integer number of attoseconds
//! (10⁻¹⁸ s) in `[0, 10¹⁸)`, with three special values (NaN, +∞, −∞) encoded by negative
//! attosecond indicators, as in Orekit. Arithmetic is exact integer arithmetic; Java's 64-bit
//! wrap-around is kept wherever Orekit lets it happen (ADR-0021 §10, "Java numeric traps").

use crate::RefsysError;
use crate::fast_long_formatter::FastLongFormatter;
use core::cmp::Ordering;

const NAN_INDICATOR: i64 = -0xFF;
const POSITIVE_INFINITY_INDICATOR: i64 = -0xFF00;
const NEGATIVE_INFINITY_INDICATOR: i64 = -0x00FF_0000;
const MILLIS_IN_SECOND: i64 = 1000;
const MICROS_IN_SECOND: i64 = 1_000_000;
const NANOS_IN_SECOND: i64 = 1_000_000_000;
const ATTOS_IN_SECOND: i64 = 1_000_000_000_000_000_000;
const ATTOS_IN_HALF_SECOND: i64 = 500_000_000_000_000_000;
/// `SPLIT * SPLIT == ATTOS_IN_SECOND`.
const SPLIT: i64 = 1_000_000_000;
const DIGITS_ATTOS: usize = 18;
const SCALING: [i64; 19] = [
    1,
    10,
    100,
    1000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
    1_000_000_000,
    10_000_000_000,
    100_000_000_000,
    1_000_000_000_000,
    10_000_000_000_000,
    100_000_000_000_000,
    1_000_000_000_000_000,
    10_000_000_000_000_000,
    100_000_000_000_000_000,
    1_000_000_000_000_000_000,
];
const SECONDS_FORMATTER: FastLongFormatter = FastLongFormatter::new(1, false, false);
const ATTOSECONDS_FORMATTER: FastLongFormatter = FastLongFormatter::new(18, true, true);
const NAN_STRING: &str = "NaN";
const POSITIVE_INFINITY_STRING: &str = "+∞";
const NEGATIVE_INFINITY_STRING: &str = "-∞";

/// The units of [`TimeOffset::from_unit`] and [`TimeOffset::rounded_time`] (Java's
/// `java.util.concurrent.TimeUnit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeUnit {
    /// 86 400 s.
    Days,
    /// 3 600 s.
    Hours,
    /// 60 s.
    Minutes,
    /// 1 s.
    Seconds,
    /// 10⁻³ s.
    Milliseconds,
    /// 10⁻⁶ s.
    Microseconds,
    /// 10⁻⁹ s.
    Nanoseconds,
}

/// A duration: integer seconds plus integer attoseconds, or NaN, +∞ or −∞.
///
/// Equality is that of the two stored integers (Orekit `equals`); ordering is
/// [`TimeOffset::compare`], which puts NaN above +∞.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeOffset {
    seconds: i64,
    atto_seconds: i64,
}

impl TimeOffset {
    /// Zero.
    pub const ZERO: Self = Self::raw(0, 0);
    /// One attosecond.
    pub const ATTOSECOND: Self = Self::raw(0, 1);
    /// One femtosecond.
    pub const FEMTOSECOND: Self = Self::raw(0, 1000);
    /// One picosecond.
    pub const PICOSECOND: Self = Self::raw(0, 1_000_000);
    /// One nanosecond.
    pub const NANOSECOND: Self = Self::raw(0, 1_000_000_000);
    /// One microsecond.
    pub const MICROSECOND: Self = Self::raw(0, 1_000_000_000_000);
    /// One millisecond.
    pub const MILLISECOND: Self = Self::raw(0, 1_000_000_000_000_000);
    /// One second.
    pub const SECOND: Self = Self::raw(1, 0);
    /// One minute.
    pub const MINUTE: Self = Self::raw(60, 0);
    /// One hour.
    pub const HOUR: Self = Self::raw(3600, 0);
    /// One day of 86 400 s.
    pub const DAY: Self = Self::raw(86_400, 0);
    /// One day with a positive leap second.
    pub const DAY_WITH_POSITIVE_LEAP: Self = Self::raw(86_401, 0);
    /// Not a number.
    pub const NAN: Self = Self::raw(0, NAN_INDICATOR);
    /// −∞.
    pub const NEGATIVE_INFINITY: Self = Self::raw(i64::MIN, NEGATIVE_INFINITY_INDICATOR);
    /// +∞.
    pub const POSITIVE_INFINITY: Self = Self::raw(i64::MAX, POSITIVE_INFINITY_INDICATOR);

    const fn raw(seconds: i64, atto_seconds: i64) -> Self {
        Self {
            seconds,
            atto_seconds,
        }
    }

    /// Builds `seconds + atto_seconds·10⁻¹⁸`, normalizing the attoseconds into `[0, 10¹⁸)`
    /// (Orekit `TimeOffset(long, long)`; the seconds wrap around as Java's `long` does).
    #[must_use]
    pub const fn new(seconds: i64, atto_seconds: i64) -> Self {
        let q = atto_seconds.wrapping_div(ATTOS_IN_SECOND);
        let r = atto_seconds.wrapping_sub(q.wrapping_mul(ATTOS_IN_SECOND));
        if r < 0 {
            Self::raw(
                seconds.wrapping_add(q).wrapping_sub(1),
                ATTOS_IN_SECOND.wrapping_add(r),
            )
        } else {
            Self::raw(seconds.wrapping_add(q), r)
        }
    }

    /// The nearest representable duration to `time` seconds (Orekit `TimeOffset(double)`):
    /// NaN stays NaN and values beyond the `i64` range become ±∞.
    #[must_use]
    // The integer conversions of rounded doubles are Java's saturating `(long)` casts, which
    // Rust's `as` reproduces exactly.
    #[allow(clippy::cast_possible_truncation)]
    pub fn from_f64(time: f64) -> Self {
        // the i64 bounds converted to double, as Java's comparison does
        #[allow(clippy::cast_precision_loss)]
        let (lo, hi) = (i64::MIN as f64, i64::MAX as f64);
        if time.is_nan() {
            Self::NAN
        } else if time < lo || time > hi {
            if time < 0.0 {
                Self::NEGATIVE_INFINITY
            } else {
                Self::POSITIVE_INFINITY
            }
        } else {
            let ti_seconds = time.round_ties_even();
            let sub_seconds = time - ti_seconds;
            #[allow(clippy::cast_precision_loss)]
            let scaled = sub_seconds * (ATTOS_IN_SECOND as f64);
            if sub_seconds < 0.0 {
                Self::raw(
                    (ti_seconds as i64).wrapping_sub(1),
                    java_round(scaled).wrapping_add(ATTOS_IN_SECOND),
                )
            } else {
                Self::raw(ti_seconds as i64, java_round(scaled))
            }
        }
    }

    /// `factor · time` (Orekit `TimeOffset(long, TimeOffset)`).
    ///
    /// # Errors
    /// [`RefsysError::OverflowInMultiplication`] when the product overflows, and
    /// [`RefsysError::NotPositive`] for `factor == i64::MIN` (whose opposite is not an `i64`).
    pub fn scaled(factor: i64, time: Self) -> Result<Self, RefsysError> {
        if factor < 0 {
            Ok(time.multiply(factor.wrapping_neg())?.negate())
        } else {
            time.multiply(factor)
        }
    }

    /// `Σ fᵢ·tᵢ` (Orekit's constructors with two to five factor/time pairs; one pair is
    /// [`TimeOffset::scaled`]). The partial sums are added left to right, as in Orekit.
    ///
    /// # Errors
    /// As [`TimeOffset::scaled`] for each term.
    pub fn linear_combination(terms: &[(i64, Self)]) -> Result<Self, RefsysError> {
        let mut iter = terms.iter();
        let Some(&(f0, t0)) = iter.next() else {
            return Ok(Self::ZERO);
        };
        let mut acc = Self::scaled(f0, t0)?;
        for &(f, t) in iter {
            acc = acc.add(Self::scaled(f, t)?);
        }
        Ok(acc)
    }

    /// The sum of any number of durations (Orekit `TimeOffset(TimeOffset...)`), normalized every
    /// nine terms as Orekit does; any NaN, or both infinities, give NaN.
    #[must_use]
    pub fn sum(times: &[Self]) -> Self {
        let mut running = RunningSum::new();
        for &t in times {
            running.add(t);
        }
        running.normalize()
    }

    /// `time` in `unit` (Orekit `TimeOffset(long, TimeUnit)`); days, hours and minutes beyond
    /// the representable range become ±∞.
    #[must_use]
    pub fn from_unit(time: i64, unit: TimeUnit) -> Self {
        let whole = |seconds_per_unit: i64| {
            let limit = (i64::MAX - seconds_per_unit / 2) / seconds_per_unit;
            if time < -limit {
                Self::NEGATIVE_INFINITY
            } else if time > limit {
                Self::POSITIVE_INFINITY
            } else {
                Self::raw(time.wrapping_mul(seconds_per_unit), 0)
            }
        };
        let fraction = |per_second: i64, attos_per_unit: i64| {
            let s = time.wrapping_div(per_second);
            let r = time
                .wrapping_sub(s.wrapping_mul(per_second))
                .wrapping_mul(attos_per_unit);
            if r < 0 {
                Self::raw(s.wrapping_sub(1), ATTOS_IN_SECOND.wrapping_add(r))
            } else {
                Self::raw(s, r)
            }
        };
        match unit {
            TimeUnit::Days => whole(Self::DAY.seconds),
            TimeUnit::Hours => whole(Self::HOUR.seconds),
            TimeUnit::Minutes => whole(Self::MINUTE.seconds),
            TimeUnit::Seconds => Self::raw(time, 0),
            TimeUnit::Milliseconds => fraction(MILLIS_IN_SECOND, Self::MILLISECOND.atto_seconds),
            TimeUnit::Microseconds => fraction(MICROS_IN_SECOND, Self::MICROSECOND.atto_seconds),
            TimeUnit::Nanoseconds => fraction(NANOS_IN_SECOND, Self::NANOSECOND.atto_seconds),
        }
    }

    /// Whether this is exactly zero.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.seconds == 0 && self.atto_seconds == 0
    }

    /// Whether this is finite (neither NaN nor infinite).
    #[must_use]
    pub const fn is_finite(self) -> bool {
        self.atto_seconds >= 0
    }

    /// Whether this is NaN.
    #[must_use]
    pub const fn is_nan(self) -> bool {
        self.atto_seconds == NAN_INDICATOR
    }

    /// Whether this is +∞ or −∞.
    #[must_use]
    pub const fn is_infinite(self) -> bool {
        self.is_positive_infinity() || self.is_negative_infinity()
    }

    /// Whether this is +∞.
    #[must_use]
    pub const fn is_positive_infinity(self) -> bool {
        self.atto_seconds == POSITIVE_INFINITY_INDICATOR
    }

    /// Whether this is −∞.
    #[must_use]
    pub const fn is_negative_infinity(self) -> bool {
        self.atto_seconds == NEGATIVE_INFINITY_INDICATOR
    }

    /// `self + t`.
    #[must_use]
    #[allow(clippy::should_implement_trait)] // Orekit's name; the operator is not provided.
    pub fn add(self, t: Self) -> Self {
        let mut running = RunningSum::new();
        running.add(self);
        running.add(t);
        running.normalize()
    }

    /// `self − t`.
    #[must_use]
    pub fn subtract(self, t: Self) -> Self {
        if self.atto_seconds < 0 || t.atto_seconds < 0 {
            if self.is_nan()
                || t.is_nan()
                || self.is_positive_infinity() && t.is_positive_infinity()
                || self.is_negative_infinity() && t.is_negative_infinity()
            {
                Self::NAN
            } else if self.is_infinite() {
                self
            } else if t.is_positive_infinity() {
                Self::NEGATIVE_INFINITY
            } else {
                Self::POSITIVE_INFINITY
            }
        } else {
            Self::new(
                self.seconds.wrapping_sub(t.seconds),
                self.atto_seconds.wrapping_sub(t.atto_seconds),
            )
        }
    }

    /// `self · p` for `p ≥ 0`.
    ///
    /// # Errors
    /// [`RefsysError::NotPositive`] for `p < 0`;
    /// [`RefsysError::OverflowInMultiplication`] when the seconds overflow.
    pub fn multiply(self, p: i64) -> Result<Self, RefsysError> {
        if p < 0 {
            return Err(RefsysError::NotPositive);
        }
        if !self.is_finite() {
            // NaN, +∞ or −∞ unchanged, except 0 · ±∞ = NaN
            return Ok(if p == 0 { Self::NAN } else { self });
        }
        let abs = if self.seconds < 0 {
            self.negate()
        } else {
            self
        };
        let p_high = p / SPLIT;
        let p_low = p - p_high * SPLIT;
        let s_high = abs.seconds.wrapping_div(SPLIT);
        let s_low = abs.seconds.wrapping_sub(s_high.wrapping_mul(SPLIT));
        let a_high = abs.atto_seconds / SPLIT;
        let a_low = abs.atto_seconds - a_high * SPLIT;
        let ps1 = p_high
            .wrapping_mul(s_low)
            .wrapping_add(p_low.wrapping_mul(s_high));
        let ps0 = p_low.wrapping_mul(s_low);
        let pa2 = p_high.wrapping_mul(a_high);
        let pa1 = p_high
            .wrapping_mul(a_low)
            .wrapping_add(p_low.wrapping_mul(a_high));
        let pa1_high = pa1.wrapping_div(SPLIT);
        let pa1_low = pa1.wrapping_sub(pa1_high.wrapping_mul(SPLIT));
        let pa0 = p_low.wrapping_mul(a_low);
        if p_high.wrapping_mul(s_high) != 0 || ps1.wrapping_div(SPLIT) != 0 {
            return Err(RefsysError::OverflowInMultiplication);
        }
        let mul = Self::new(
            SPLIT
                .wrapping_mul(ps1)
                .wrapping_add(ps0)
                .wrapping_add(pa2)
                .wrapping_add(pa1_high),
            SPLIT.wrapping_mul(pa1_low).wrapping_add(pa0),
        );
        Ok(if self.seconds < 0 { mul.negate() } else { mul })
    }

    /// `self / q` for `q > 0`, rounded towards −∞ to the attosecond.
    ///
    /// # Errors
    /// [`RefsysError::NotStrictlyPositive`] for `q ≤ 0`; an error of [`TimeOffset::multiply`]
    /// from the partial products.
    pub fn divide(self, q: i32) -> Result<Self, RefsysError> {
        if q <= 0 {
            return Err(RefsysError::NotStrictlyPositive);
        }
        if !self.is_finite() {
            return Ok(self);
        }
        let q = i64::from(q);
        let s_sec = self.seconds / q;
        let r_sec = self.seconds - s_sec * q;
        let s_k = ATTOS_IN_SECOND / q;
        let r_k = ATTOS_IN_SECOND - s_k * q;
        let ts_sec = Self::new(0, s_sec);
        let tr_sec = Self::new(0, r_sec);
        Ok(Self::sum(&[
            ts_sec.multiply(s_k)?.multiply(q)?,
            ts_sec.multiply(r_k)?,
            tr_sec.multiply(s_k)?,
            // q is an int, so r_sec · r_k < q² does not overflow
            Self::new(0, (self.atto_seconds + r_sec * r_k) / q),
        ]))
    }

    /// `−self`.
    #[must_use]
    pub const fn negate(self) -> Self {
        if self.atto_seconds < 0 {
            if self.is_nan() {
                self
            } else if self.seconds < 0 {
                Self::POSITIVE_INFINITY
            } else {
                Self::NEGATIVE_INFINITY
            }
        } else {
            Self::new(
                self.seconds.wrapping_neg(),
                self.atto_seconds.wrapping_neg(),
            )
        }
    }

    /// This duration rounded to a whole number of `unit` (Orekit `getRoundedTime`); special
    /// values give `i64::MAX` (NaN, +∞) or `i64::MIN` (−∞).
    #[must_use]
    pub fn rounded_time(self, unit: TimeUnit) -> i64 {
        if self.atto_seconds < 0 {
            return if self.is_nan() || self.seconds >= 0 {
                i64::MAX
            } else {
                i64::MIN
            };
        }
        let sign: i64 = if self.seconds < 0 { -1 } else { 1 };
        let whole = |per: i64| {
            sign.wrapping_mul(
                sign.wrapping_mul(self.seconds)
                    .wrapping_add(per / 2)
                    .wrapping_div(per),
            )
        };
        let fraction = |per_second: i64, attos: i64| {
            self.seconds
                .wrapping_mul(per_second)
                .wrapping_add((self.atto_seconds + attos / 2) / attos)
        };
        match unit {
            TimeUnit::Days => whole(Self::DAY.seconds),
            TimeUnit::Hours => whole(Self::HOUR.seconds),
            TimeUnit::Minutes => whole(Self::MINUTE.seconds),
            TimeUnit::Seconds => self
                .seconds
                .wrapping_add(i64::from(self.atto_seconds >= ATTOS_IN_SECOND / 2)),
            TimeUnit::Milliseconds => fraction(MILLIS_IN_SECOND, Self::MILLISECOND.atto_seconds),
            TimeUnit::Microseconds => fraction(MICROS_IN_SECOND, Self::MICROSECOND.atto_seconds),
            TimeUnit::Nanoseconds => fraction(NANOS_IN_SECOND, Self::NANOSECOND.atto_seconds),
        }
    }

    /// This duration rounded to `fraction_digits` decimal digits of a second (Orekit
    /// `getRoundedOffset`); special values give zero.
    #[must_use]
    pub fn rounded_offset(self, fraction_digits: i32) -> Self {
        if self.atto_seconds < 0 {
            return Self::ZERO;
        }
        let index = 18_i32.wrapping_sub(fraction_digits).clamp(0, 18);
        let scaling = scale(usize::try_from(index).unwrap_or(0));
        Self::new(
            self.seconds,
            ((self.atto_seconds + scaling / 2) / scaling) * scaling,
        )
    }

    /// The whole seconds (for −∞ and +∞, `i64::MIN` and `i64::MAX`; for NaN, 0).
    #[must_use]
    pub const fn seconds(self) -> i64 {
        self.seconds
    }

    /// The attoseconds in `[0, 10¹⁸)`, or the negative special-value indicator.
    #[must_use]
    pub const fn atto_seconds(self) -> i64 {
        self.atto_seconds
    }

    /// The duration in seconds as the nearest `f64` (Orekit `toDouble`).
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // Java's long-to-double conversions, kept on purpose
    pub fn to_f64(self) -> f64 {
        if self.is_finite() {
            let mut close_seconds = self.seconds;
            let mut signed_attos = self.atto_seconds;
            if self.atto_seconds > ATTOS_IN_HALF_SECOND {
                // closer to the next second: keep precision by counting from it
                close_seconds = close_seconds.wrapping_add(1);
                signed_attos -= ATTOS_IN_SECOND;
            }
            close_seconds as f64 + signed_attos as f64 / ATTOS_IN_SECOND as f64
        } else if self.is_nan() {
            f64::NAN
        } else {
            f64::INFINITY.copysign(self.seconds as f64)
        }
    }

    /// Parses a decimal duration in seconds, with an optional sign, fraction and exponent, or
    /// `"+∞"`, `"-∞"` or `"NaN"` in any case (Orekit `TimeOffset.parse`). Digits beyond the
    /// attosecond are dropped, too large values give ±∞ and too small ones zero.
    ///
    /// # Errors
    /// [`RefsysError::CannotParseData`] when the text has another form.
    #[allow(clippy::too_many_lines)] // one loop, as in Orekit, keeps the port reviewable
    pub fn parse(s: &str) -> Result<Self, RefsysError> {
        // Java iterates over UTF-16 code units; any non-ASCII unit ends the numeric loop
        let units: Vec<u16> = s.encode_utf16().collect();
        let length = units.len();
        let mut significand_sign: i64 = 1;
        let mut exponent_sign: i32 = 1;
        let mut separator_index = length;
        let mut exponent_index = length;
        let mut before_separator: i64 = 0;
        let mut after_separator: i64 = 0;
        let mut exponent: i32 = 0;
        let mut digits_before: i32 = 0;
        let mut digits_after: usize = 0;
        let mut digits_exponent: i32 = 0;
        let mut index = 0;
        while let Some(&c) = units.get(index) {
            if let Some(d) = ascii_digit(c) {
                if separator_index == length {
                    digits_before += 1;
                    before_separator = before_separator.wrapping_mul(10).wrapping_add(d);
                    if digits_before > 19 || before_separator < 0 {
                        break;
                    }
                } else if exponent_index == length {
                    if digits_after < DIGITS_ATTOS {
                        after_separator = after_separator * 10 + d;
                        digits_after += 1;
                    }
                } else {
                    digits_exponent += 1;
                    exponent = exponent
                        .wrapping_mul(10)
                        .wrapping_add(i32::try_from(d).unwrap_or(0));
                    if digits_exponent > 10 || exponent < 0 {
                        break;
                    }
                }
            } else if c == u16::from(b'.') && separator_index == length {
                separator_index = index;
            } else if (c == u16::from(b'e') || c == u16::from(b'E')) && exponent_index == length {
                if separator_index == length {
                    separator_index = index;
                }
                exponent_index = index;
            } else if c == u16::from(b'-') {
                if index == 0 {
                    significand_sign = -1;
                } else if index == exponent_index + 1 {
                    exponent_sign = -1;
                } else {
                    break;
                }
            } else if c == u16::from(b'+') {
                if index == 0 {
                    significand_sign = 1;
                } else if index == exponent_index + 1 {
                    exponent_sign = 1;
                } else {
                    break;
                }
            } else {
                break;
            }
            index += 1;
        }

        if length == 0 || index < length {
            return if s == NEGATIVE_INFINITY_STRING {
                Ok(Self::NEGATIVE_INFINITY)
            } else if s == POSITIVE_INFINITY_STRING {
                Ok(Self::POSITIVE_INFINITY)
            } else if s.eq_ignore_ascii_case(NAN_STRING) {
                Ok(Self::NAN)
            } else {
                Err(RefsysError::CannotParseData)
            };
        }

        let exponent = usize::try_from(exponent).unwrap_or(usize::MAX);
        let (seconds, attoseconds);
        if exponent_sign < 0 {
            if exponent >= SCALING.len() {
                seconds = 0;
                attoseconds = if exponent - DIGITS_ATTOS >= SCALING.len() {
                    0
                } else {
                    before_separator / scale(exponent - DIGITS_ATTOS)
                };
            } else {
                let seconds_multiplier = scale(exponent);
                let atto_before_multiplier = scale(DIGITS_ATTOS - exponent);
                seconds = before_separator / seconds_multiplier;
                let mut attos = (before_separator - seconds * seconds_multiplier)
                    .wrapping_mul(atto_before_multiplier);
                while digits_after + exponent > DIGITS_ATTOS {
                    // drop the digits below one attosecond
                    after_separator /= 10;
                    digits_after -= 1;
                }
                let atto_after_multiplier = scale(DIGITS_ATTOS - exponent - digits_after);
                attos = attos.wrapping_add(after_separator.wrapping_mul(atto_after_multiplier));
                attoseconds = attos;
            }
        } else if exponent >= SCALING.len() {
            return Ok(if before_separator == 0 && after_separator == 0 {
                Self::ZERO
            } else if significand_sign < 0 {
                Self::NEGATIVE_INFINITY
            } else {
                Self::POSITIVE_INFINITY
            });
        } else {
            let seconds_multiplier = scale(exponent);
            let mut secs = before_separator.wrapping_mul(seconds_multiplier);
            if exponent > digits_after {
                secs =
                    secs.wrapping_add(after_separator.wrapping_mul(scale(exponent - digits_after)));
                attoseconds = 0;
            } else {
                let q = after_separator / scale(digits_after - exponent);
                secs = secs.wrapping_add(q);
                attoseconds = (after_separator - q * scale(digits_after - exponent))
                    .wrapping_mul(scale(DIGITS_ATTOS - digits_after + exponent));
            }
            seconds = secs;
        }
        Ok(Self::new(
            significand_sign.wrapping_mul(seconds),
            significand_sign.wrapping_mul(attoseconds),
        ))
    }

    /// The comparison of Orekit `compareTo`: finite values in numeric order, −∞ below every
    /// value, +∞ above every finite value, NaN above +∞ and equal to itself.
    #[must_use]
    pub fn compare(self, other: Self) -> Ordering {
        if self.is_finite() {
            if other.is_finite() {
                if self.seconds == other.seconds {
                    self.atto_seconds.cmp(&other.atto_seconds)
                } else {
                    self.seconds.cmp(&other.seconds)
                }
            } else if other.is_negative_infinity() {
                Ordering::Greater
            } else {
                Ordering::Less
            }
        } else if self.is_nan() {
            if other.is_nan() {
                Ordering::Equal
            } else {
                Ordering::Greater
            }
        } else if other.is_nan() {
            Ordering::Less
        } else {
            self.seconds.cmp(&other.seconds)
        }
    }

    /// The text of Orekit `toString`: `"NaN"`, `"+∞"`, `"-∞"`, or the signed seconds, a point and
    /// the 18 attosecond digits.
    #[must_use]
    pub fn to_text(self) -> String {
        if self.atto_seconds < 0 {
            return if self.is_nan() {
                NAN_STRING.to_owned()
            } else if self.is_positive_infinity() {
                POSITIVE_INFINITY_STRING.to_owned()
            } else {
                NEGATIVE_INFINITY_STRING.to_owned()
            };
        }
        let mut out = String::new();
        let abs = if self.seconds < 0 {
            out.push('-');
            self.negate()
        } else {
            self
        };
        // Neither formatter can fail here: the seconds formatter allows any width and the
        // attoseconds are below 10^18, at most 18 digits. Orekit treats a failure as an
        // internal error; the port falls back to the special-value text, never reached.
        if SECONDS_FORMATTER
            .append_to(&mut out, abs.seconds)
            .and_then(|()| {
                out.push('.');
                ATTOSECONDS_FORMATTER.append_to(&mut out, abs.atto_seconds)
            })
            .is_err()
        {
            return NAN_STRING.to_owned();
        }
        out
    }
}

impl core::fmt::Display for TimeOffset {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_text())
    }
}

/// `10^i` for `i` in `0..=18`. Every call site keeps `i` in that range, as Orekit's array
/// indexing does; an out-of-range index (unreachable) gives 1 rather than a panic.
fn scale(i: usize) -> i64 {
    SCALING.get(i).copied().unwrap_or(1)
}

/// The value of an ASCII decimal digit code unit.
fn ascii_digit(c: u16) -> Option<i64> {
    (u16::from(b'0')..=u16::from(b'9'))
        .contains(&c)
        .then(|| i64::from(c - u16::from(b'0')))
}

/// Java's `Math.round(double)`: the nearest `long`, ties towards +∞, NaN to 0, saturating.
#[allow(clippy::cast_possible_truncation)] // Java's saturating (long) cast
fn java_round(x: f64) -> i64 {
    if x.is_nan() {
        return 0;
    }
    let f = x.floor();
    // x - floor(x) is exact for every finite double
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    r as i64
}

/// The running sum of Orekit's private `RunningSum`: plain 64-bit additions, normalized every
/// nine terms before the attoseconds can overflow, with the special values tracked as flags.
struct RunningSum {
    seconds: i64,
    atto_seconds: i64,
    added_nan: bool,
    added_positive_infinity: bool,
    added_negative_infinity: bool,
    count_down: u32,
}

impl RunningSum {
    const COUNT_DOWN_MAX: u32 = 9;

    const fn new() -> Self {
        Self {
            seconds: 0,
            atto_seconds: 0,
            added_nan: false,
            added_positive_infinity: false,
            added_negative_infinity: false,
            count_down: Self::COUNT_DOWN_MAX,
        }
    }

    fn add(&mut self, term: TimeOffset) {
        if term.is_finite() {
            self.seconds = self.seconds.wrapping_add(term.seconds);
            self.atto_seconds = self.atto_seconds.wrapping_add(term.atto_seconds);
            self.count_down -= 1;
            if self.count_down == 0 {
                self.normalize();
            }
        } else if term.is_negative_infinity() {
            self.added_negative_infinity = true;
        } else if term.is_positive_infinity() {
            self.added_positive_infinity = true;
        } else {
            self.added_nan = true;
        }
    }

    fn normalize(&mut self) -> TimeOffset {
        self.count_down = Self::COUNT_DOWN_MAX - 1;
        let result =
            if self.added_nan || self.added_negative_infinity && self.added_positive_infinity {
                TimeOffset::NAN
            } else if self.added_negative_infinity {
                TimeOffset::NEGATIVE_INFINITY
            } else if self.added_positive_infinity {
                TimeOffset::POSITIVE_INFINITY
            } else {
                TimeOffset::new(self.seconds, self.atto_seconds)
            };
        self.seconds = result.seconds;
        self.atto_seconds = result.atto_seconds;
        result
    }
}
