// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Two-line element sets: the fixed-column format of Vallado et al. (2006), Appendix B, Figure 11
//! (p. 30), with the checksum rule of p. 31.

use crate::error::Sgp4Error;

/// Two-digit epoch years `57..=99` are 1957–1999 and `00..=56` are 2000–2056.
///
/// FerroAstro decision (founder decision 2026-12-30, "AIAA values, documented (Recommended)";
/// ADR-0023 amendment of 2026-12-30): neither equation source states a pivot on the pages read.
/// 1957 is the first year of artificial satellites. Only the calendar epoch depends on it, not the
/// propagation in minutes since epoch.
pub const EPOCH_YEAR_PIVOT: u32 = 57;

/// The mean elements and identifiers of one TLE, in the units the TLE prints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tle {
    /// Satellite catalogue number (columns 3–7).
    pub satellite_number: u32,
    /// Four-digit epoch year, from the two-digit field by [`EPOCH_YEAR_PIVOT`].
    pub epoch_year: u32,
    /// Epoch day of year plus fraction (1.0 is 0h on 1 January), UTC.
    pub epoch_day: f64,
    /// `B*` drag term, per Earth radius.
    pub bstar_per_er: f64,
    /// Inclination, degrees.
    pub inclination_deg: f64,
    /// Right ascension of the ascending node, degrees.
    pub raan_deg: f64,
    /// Eccentricity.
    pub eccentricity: f64,
    /// Argument of perigee, degrees.
    pub arg_perigee_deg: f64,
    /// Mean anomaly, degrees.
    pub mean_anomaly_deg: f64,
    /// Mean motion (the TLE's, Kozai-type), revolutions per day.
    pub mean_motion_rev_day: f64,
}

/// Columns `from..=to` (1-based, inclusive) of `line`.
fn cols(line: &str, from: usize, to: usize) -> &str {
    line.get(from - 1..to).unwrap_or("")
}

fn fmt_err(line: u8, field: &'static str, problem: impl Into<String>) -> Sgp4Error {
    Sgp4Error::TleFormat {
        line,
        field,
        problem: problem.into(),
    }
}

fn parse_f64(line: u8, field: &'static str, text: &str) -> Result<f64, Sgp4Error> {
    let t = text.trim();
    let v: f64 = t
        .parse()
        .map_err(|e| fmt_err(line, field, format!("{t:?} does not parse: {e}")))?;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(fmt_err(line, field, format!("{t:?} is not finite")))
    }
}

fn parse_u32(line: u8, field: &'static str, text: &str) -> Result<u32, Sgp4Error> {
    let t = text.trim();
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
        return Err(fmt_err(line, field, format!("{t:?} is not a digit string")));
    }
    t.parse()
        .map_err(|e| fmt_err(line, field, format!("{t:?} does not parse: {e}")))
}

/// Decode an exponent field `SMMMMMSE` (sign, five mantissa digits with an implied leading
/// decimal point, exponent sign and digit): `s · 0.MMMMM × 10^(±E)` (Figure 11).
fn parse_implied(line: u8, field: &'static str, text: &str) -> Result<f64, Sgp4Error> {
    let b = text.as_bytes();
    if b.len() != 8 {
        return Err(fmt_err(line, field, "field is not 8 columns"));
    }
    let sign = match b.first() {
        Some(b' ' | b'+') => 1.0,
        Some(b'-') => -1.0,
        _ => return Err(fmt_err(line, field, format!("bad sign in {text:?}"))),
    };
    let mantissa = text.get(1..6).unwrap_or("");
    let mantissa = mantissa.trim();
    if mantissa.is_empty() || !mantissa.bytes().all(|c| c.is_ascii_digit()) {
        return Err(fmt_err(line, field, format!("bad mantissa in {text:?}")));
    }
    let m = parse_f64(line, field, &format!("0.{mantissa}"))?;
    let exp_sign: i32 = match b.get(6) {
        Some(b'-') => -1,
        Some(b'+' | b' ') => 1,
        _ => {
            return Err(fmt_err(
                line,
                field,
                format!("bad exponent sign in {text:?}"),
            ));
        }
    };
    let exp_digit = match b.get(7) {
        Some(d) if d.is_ascii_digit() => i32::from(*d - b'0'),
        _ => return Err(fmt_err(line, field, format!("bad exponent in {text:?}"))),
    };
    Ok(sign * m * 10f64.powi(exp_sign * exp_digit))
}

/// Modulo-10 checksum of columns 1–68: digits count their value, a minus sign counts 1, every
/// other character 0 (Vallado et al. 2006, p. 31, quoting Kelso).
fn checksum(line: &str) -> u8 {
    let sum: u32 = cols(line, 1, 68)
        .bytes()
        .map(|c| match c {
            b'0'..=b'9' => u32::from(c - b'0'),
            b'-' => 1,
            _ => 0,
        })
        .sum();
    // a value below 10 always fits a u8
    u8::try_from(sum % 10).unwrap_or(0)
}

fn check_line(line: &str, n: u8) -> Result<(), Sgp4Error> {
    if !line.is_ascii() {
        return Err(fmt_err(n, "line", "not ASCII"));
    }
    if line.len() < 69 {
        return Err(fmt_err(
            n,
            "line",
            format!("{} columns, need 69", line.len()),
        ));
    }
    let card = if n == 1 { "1" } else { "2" };
    if cols(line, 1, 1) != card {
        return Err(fmt_err(n, "card number", format!("column 1 is not {card}")));
    }
    let printed = match line.as_bytes().get(68) {
        Some(d) if d.is_ascii_digit() => *d - b'0',
        _ => return Err(fmt_err(n, "checksum", "column 69 is not a digit")),
    };
    let computed = checksum(line);
    if computed != printed {
        return Err(Sgp4Error::TleChecksum {
            line: n,
            computed,
            printed,
        });
    }
    Ok(())
}

impl Tle {
    /// Parse a TLE from its two lines (69 columns each; trailing characters, such as the
    /// start/stop/step that Appendix D appends to line 2, are ignored).
    ///
    /// The mean-motion derivative fields (columns 34–43 and 45–52 of line 1) are not decoded:
    /// "The mean motion rates are not used by SGP4" (Vallado et al. 2006, p. 31).
    ///
    /// # Errors
    /// [`Sgp4Error::TleFormat`] for a malformed line, [`Sgp4Error::TleChecksum`] for a checksum
    /// mismatch.
    pub fn parse(line1: &str, line2: &str) -> Result<Self, Sgp4Error> {
        check_line(line1, 1)?;
        check_line(line2, 2)?;
        let sat1 = parse_u32(1, "satellite number", cols(line1, 3, 7))?;
        let sat2 = parse_u32(2, "satellite number", cols(line2, 3, 7))?;
        if sat1 != sat2 {
            return Err(fmt_err(
                2,
                "satellite number",
                format!("{sat2} differs from line 1's {sat1}"),
            ));
        }
        let yy = parse_u32(1, "epoch year", cols(line1, 19, 20))?;
        let epoch_year = if yy >= EPOCH_YEAR_PIVOT {
            1900 + yy
        } else {
            2000 + yy
        };
        let epoch_day = parse_f64(1, "epoch day", cols(line1, 21, 32))?;
        let bstar_per_er = parse_implied(1, "bstar", cols(line1, 54, 61))?;
        let ecc_digits = cols(line2, 27, 33).trim();
        if ecc_digits.is_empty() || !ecc_digits.bytes().all(|c| c.is_ascii_digit()) {
            return Err(fmt_err(
                2,
                "eccentricity",
                format!("{ecc_digits:?} is not a digit string"),
            ));
        }
        let eccentricity = parse_f64(2, "eccentricity", &format!("0.{ecc_digits}"))?;
        Ok(Self {
            satellite_number: sat1,
            epoch_year,
            epoch_day,
            bstar_per_er,
            inclination_deg: parse_f64(2, "inclination", cols(line2, 9, 16))?,
            raan_deg: parse_f64(2, "right ascension of the node", cols(line2, 18, 25))?,
            eccentricity,
            arg_perigee_deg: parse_f64(2, "argument of perigee", cols(line2, 35, 42))?,
            mean_anomaly_deg: parse_f64(2, "mean anomaly", cols(line2, 44, 51))?,
            mean_motion_rev_day: parse_f64(2, "mean motion", cols(line2, 53, 63))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The Appendix C example TLE of Vallado et al. (2006), p. 32 (format tests only; no expected
    // physical value is taken from it here).
    const L1: &str = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753";
    const L2: &str = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667";

    #[test]
    fn parses_the_fixed_columns() {
        let t = Tle::parse(L1, L2).unwrap();
        assert_eq!(t.satellite_number, 5);
        assert_eq!(t.epoch_year, 2000); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert!((t.epoch_day - 179.784_950_62).abs() < 1e-12); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert!((t.bstar_per_er - 0.280_98e-4).abs() < 1e-18); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert!((t.eccentricity - 0.185_966_7).abs() < 1e-15); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert!((t.inclination_deg - 34.2682).abs() < 1e-12); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert!((t.mean_motion_rev_day - 10.824_191_57).abs() < 1e-12); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
    }

    #[test]
    fn pivot_maps_57_to_1957_and_56_to_2056() {
        let mk = |yy: &str| {
            let mut l1 = L1.to_string();
            l1.replace_range(18..20, yy);
            // re-stamp the checksum
            let c = checksum(&l1);
            l1.replace_range(68..69, &c.to_string());
            Tle::parse(&l1, L2).unwrap().epoch_year
        };
        assert_eq!(mk("57"), 1957); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert_eq!(mk("99"), 1999); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert_eq!(mk("00"), 2000); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert_eq!(mk("56"), 2056); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
    }

    #[test]
    fn rejects_bad_checksum_card_and_satellite_number() {
        let bad = L1.replace("4753", "4754");
        assert_eq!(Tle::parse(&bad, L2).unwrap_err().code(), "FA-E1801");
        let bad = L2.replacen('2', "3", 1);
        assert_eq!(Tle::parse(L1, &bad).unwrap_err().code(), "FA-E1800");
        assert_eq!(Tle::parse(&L1[..60], L2).unwrap_err().code(), "FA-E1800");
    }

    #[test]
    fn negative_bstar_is_accepted() {
        assert!((parse_implied(1, "b", "-12345-3").unwrap() + 0.123_45e-3).abs() < 1e-18); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
        assert!((parse_implied(1, "b", " 12345+1").unwrap() - 1.2345).abs() < 1e-15); // lint: allow-literal(TLE field decoding check: the digits printed in the test line)
    }
}
