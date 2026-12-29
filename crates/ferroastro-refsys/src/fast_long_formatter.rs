// SPDX-FileCopyrightText: Copyright 2022-2026 Thales Alenia Space
// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Port of Orekit 14.0 `src/main/java/org/orekit/utils/formatting/FastLongFormatter.java`.
//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.
//!
//! Decimal formatting of a 64-bit integer with a minimum width, zero or space padding and an
//! optional refusal to exceed the width. Crate-private: only the time types use it.

use crate::RefsysError;

/// A decimal formatter for `i64`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FastLongFormatter {
    width: usize,
    zero_padding: bool,
    forbid_width_overstep: bool,
}

impl FastLongFormatter {
    pub(crate) const fn new(width: usize, zero_padding: bool, forbid_width_overstep: bool) -> Self {
        Self {
            width,
            zero_padding,
            forbid_width_overstep,
        }
    }

    /// Appends `value` to `out`.
    pub(crate) fn append_to(self, out: &mut String, value: i64) -> Result<(), RefsysError> {
        // digits are produced least significant first, then reversed
        let mut digits: Vec<u8> = Vec::with_capacity(self.width.max(20));
        let mut remaining: i64 = if value == i64::MIN {
            // special case for -9223372036854775808, whose opposite is not representable
            digits.push(b'8');
            922_337_203_685_477_580
        } else {
            value.wrapping_abs()
        };
        loop {
            // remaining is non-negative here
            let d = u8::try_from(remaining % 10).unwrap_or(0);
            digits.push(b'0' + d);
            remaining /= 10;
            if remaining <= 0 {
                break;
            }
        }
        if self.zero_padding {
            if value < 0 {
                // zero padding a negative value goes between the minus sign and the digits
                while digits.len() < self.width.saturating_sub(1) {
                    digits.push(b'0');
                }
                digits.push(b'-');
            } else {
                while digits.len() < self.width {
                    digits.push(b'0');
                }
            }
        } else {
            if value < 0 {
                // space padding a negative value goes before the minus sign
                digits.push(b'-');
            }
            while digits.len() < self.width {
                digits.push(b' ');
            }
        }
        if self.forbid_width_overstep && digits.len() > self.width {
            return Err(RefsysError::WidthExceeded);
        }
        out.extend(digits.iter().rev().map(|&b| char::from(b)));
        Ok(())
    }
}
