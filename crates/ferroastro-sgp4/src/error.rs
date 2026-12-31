// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Errors of `ferroastro-sgp4`, codes `FA-E1800`–`FA-E1899` (range reserved in
//! `ferroastro-core`'s `error.rs`; this crate has no dependencies, so it defines its own type and
//! mirrors the code strings, as `ferroastro-refsys` does).
//!
//! These codes are FerroAstro's own. They are **not** the error codes of the Appendix E mode of
//! Vallado et al. (2006): neither that paper's pages 1–33 nor Spacetrack Report No. 3 lists those
//! codes or their thresholds, so they are not reproduced (ADR-0023, amendment of 2026-12-30).

use core::fmt;

/// An error of TLE parsing, SGP4 initialisation or SGP4 propagation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Sgp4Error {
    /// `FA-E1800`: a TLE line is malformed (length, card number, a field that does not parse, or
    /// two lines with different satellite numbers).
    TleFormat {
        /// Line number, 1 or 2.
        line: u8,
        /// The field, e.g. `"eccentricity"`.
        field: &'static str,
        /// What is wrong.
        problem: String,
    },
    /// `FA-E1801`: a TLE line's modulo-10 checksum (column 69) does not match its columns 1–68.
    TleChecksum {
        /// Line number, 1 or 2.
        line: u8,
        /// The digit computed from columns 1–68.
        computed: u8,
        /// The digit printed in column 69.
        printed: u8,
    },
    /// `FA-E1802`: a mean element at epoch is outside the domain of the equations (for example
    /// eccentricity outside `[0, 1)`, a non-positive mean motion, or an inclination outside
    /// 0°–180°).
    ElementDomain {
        /// The element.
        quantity: &'static str,
        /// The rejected value.
        value: f64,
        /// Its unit.
        unit: &'static str,
        /// The valid range.
        valid: &'static str,
    },
    /// `FA-E1803`: the element set is on the deep-space branch (period from the recovered mean
    /// motion of 225 min or more). SDP4 is not implemented (ADR-0023 §2).
    DeepSpaceUnsupported {
        /// The period `2π/n''` in minutes.
        period_min: f64,
    },
    /// `FA-E1804`: an equation became undefined (mean eccentricity outside `[0, 1)`, `a ≤ 0`,
    /// `p_L ≤ 0`, `r ≤ 0`, `η ≥ 1`, `e₀ = 0`) in a regime where the Appendix E mode applies a
    /// guard, error trap or decay check whose rule the equation sources do not settle (ADR-0023,
    /// amendment of 2026-12-30: the low-eccentricity drag guard, the error and decay thresholds).
    /// The crate stops there instead of guessing. It does not detect those regimes before an
    /// equation fails: there it returns a state (see the `# Warning` on [`crate::Sgp4::propagate`]).
    Unsettled {
        /// Which open item applies.
        item: &'static str,
        /// The quantity and value that reached it.
        detail: String,
    },
    /// `FA-E1805`: the Kepler iteration for `E + ω` did not reach its tolerance within the
    /// iteration cap ([`crate::KEPLER_TOLERANCE`], [`crate::KEPLER_MAX_ITERATIONS`]).
    KeplerNoConvergence {
        /// The last Newton correction, in radians.
        last_step: f64,
    },
    /// `FA-E1806`: a non-finite input time or a non-finite result.
    NonFinite {
        /// The quantity.
        quantity: &'static str,
    },
}

impl Sgp4Error {
    /// The stable `FA-Exxxx` code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::TleFormat { .. } => "FA-E1800",
            Self::TleChecksum { .. } => "FA-E1801",
            Self::ElementDomain { .. } => "FA-E1802",
            Self::DeepSpaceUnsupported { .. } => "FA-E1803",
            Self::Unsettled { .. } => "FA-E1804",
            Self::KeplerNoConvergence { .. } => "FA-E1805",
            Self::NonFinite { .. } => "FA-E1806",
        }
    }
}

impl fmt::Display for Sgp4Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.code();
        match self {
            Self::TleFormat {
                line,
                field,
                problem,
            } => write!(
                f,
                "{code}: TLE line {line}, field {field}: {problem}; fix: supply a standard two-line element set"
            ),
            Self::TleChecksum {
                line,
                computed,
                printed,
            } => write!(
                f,
                "{code}: TLE line {line} checksum is {printed} but columns 1-68 give {computed}; fix: check the line for a transcription error"
            ),
            Self::ElementDomain {
                quantity,
                value,
                unit,
                valid,
            } => write!(
                f,
                "{code}: {quantity} = {value} {unit} is outside the valid range {valid}"
            ),
            Self::DeepSpaceUnsupported { period_min } => write!(
                f,
                "{code}: period {period_min} min is on the deep-space branch (225 min or more); SDP4 is not implemented (ADR-0023 section 2)"
            ),
            Self::Unsettled { item, detail } => write!(
                f,
                "{code}: unsettled rule ({item}): {detail}; the equation sources do not settle the Appendix E behaviour here (ADR-0023, amendment of 2026-12-30)"
            ),
            Self::KeplerNoConvergence { last_step } => write!(
                f,
                "{code}: Kepler iteration for E + omega did not converge (last step {last_step} rad)"
            ),
            Self::NonFinite { quantity } => {
                write!(f, "{code}: {quantity} is not finite")
            }
        }
    }
}

impl std::error::Error for Sgp4Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_distinct_and_in_range() {
        let all = [
            Sgp4Error::TleFormat {
                line: 1,
                field: "x",
                problem: String::new(),
            },
            Sgp4Error::TleChecksum {
                line: 1,
                computed: 0,
                printed: 1,
            },
            Sgp4Error::ElementDomain {
                quantity: "x",
                value: 0.0,
                unit: "1",
                valid: "",
            },
            Sgp4Error::DeepSpaceUnsupported { period_min: 300.0 }, // lint: allow-literal(dummy value to build an error variant)
            Sgp4Error::Unsettled {
                item: "x",
                detail: String::new(),
            },
            Sgp4Error::KeplerNoConvergence { last_step: 1.0 },
            Sgp4Error::NonFinite { quantity: "x" },
        ];
        let mut seen = std::collections::HashSet::new();
        for e in &all {
            let c = e.code();
            assert!(seen.insert(c), "duplicate {c}");
            assert!(c.starts_with("FA-E18"), "{c}");
            assert!(e.to_string().starts_with(c));
        }
    }
}
