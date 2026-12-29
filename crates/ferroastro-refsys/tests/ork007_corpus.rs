// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-007: `ferroastro-refsys` against the orekit14 corpora of the first O2 unit
//! (`ci/corpus/orekit14/orekit14-time-offset.csv` and `orekit14-date-components.csv`).
//!
//! Each row is `op,args,result` (grammar in `ci/oracles/orekit14/RefsysTime.java`). The test
//! decodes the inputs, calls the Rust item, encodes its result in the same text form and compares
//! the two strings: values, field errors and error kinds must be identical (exact class,
//! ADR-0021 §5). The mismatch count is checked against its pre-registered vector, and the row
//! count against the vector that pins the corpus (whose data-row SHA-256 the pytest
//! `test_orekit14_refsys_corpus.py` checks). No expected value is computed by the code under test.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test helpers decoding the corpus: a malformed row is a test failure with a clear message"
)]

use ferroastro_refsys::RefsysError;
use ferroastro_refsys::time::{DateComponents, Month, TimeOffset, TimeUnit};
use ferroastro_vectors::VectorSet;
use std::cmp::Ordering;
use std::fmt::Write as _;
use std::path::PathBuf;

fn corpus(family: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../ci/corpus/orekit14")
        .join(format!("orekit14-{family}.csv"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The data rows after the column line.
fn rows(text: &str) -> Vec<&str> {
    let mut lines = text.lines().skip_while(|l| l.starts_with('#'));
    assert_eq!(lines.next(), Some("op,args,result"));
    lines.collect()
}

// ------------------------------------------------------------------ encoding (Java side's)

fn enc_offset(t: TimeOffset) -> String {
    // Display must give the same text as to_text (Orekit's toString)
    assert_eq!(t.to_string(), t.to_text());
    format!("{}:{}", t.seconds(), t.atto_seconds())
}

fn enc_str(s: &str) -> String {
    let mut out = String::from("s");
    for b in s.as_bytes() {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn dec_str(field: &str) -> String {
    let hex = field.strip_prefix('s').expect("string field");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex byte"))
        .collect();
    String::from_utf8(bytes).expect("UTF-8")
}

fn dec_offset(field: &str) -> TimeOffset {
    let (s, a) = field.split_once(':').expect("seconds:attoseconds");
    // rebuild the exact stored pair: specials are their constants, finite pairs are normalized
    let (s, a): (i64, i64) = (s.parse().expect("i64"), a.parse().expect("i64"));
    for special in [
        TimeOffset::NAN,
        TimeOffset::POSITIVE_INFINITY,
        TimeOffset::NEGATIVE_INFINITY,
    ] {
        if special.seconds() == s && special.atto_seconds() == a {
            return special;
        }
    }
    let t = TimeOffset::new(s, a);
    assert!(
        t.seconds() == s && t.atto_seconds() == a,
        "non-normalized pair {field}"
    );
    t
}

/// Java's `Double.toHexString`.
fn java_hex(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let bits = x.to_bits();
    let sign = if bits >> 63 == 1 { "-" } else { "" };
    let exp = i64::try_from((bits >> 52) & 0x7ff).expect("11 bits");
    let frac = bits & ((1_u64 << 52) - 1);
    if exp == 0 && frac == 0 {
        return format!("{sign}0x0.0p0");
    }
    let mut digits = format!("{frac:013x}");
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    if exp == 0 {
        format!("{sign}0x0.{digits}p-1022")
    } else {
        format!("{sign}0x1.{digits}p{}", exp - 1023) // lint: allow-literal(IEEE 754 binary64 exponent bias)
    }
}

/// Parses Java's `Double.toHexString` output.
fn parse_java_hex(s: &str) -> f64 {
    match s {
        "NaN" => return f64::NAN,
        "Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let (neg, body) = s.strip_prefix('-').map_or((false, s), |b| (true, b));
    let body = body.strip_prefix("0x").expect("0x");
    let (mant, exp) = body.split_once('p').expect("p");
    let (lead, frac) = mant.split_once('.').expect(".");
    let exp: i64 = exp.parse().expect("exponent");
    let mut frac_bits = u64::from_str_radix(frac, 16).expect("fraction");
    frac_bits <<= 4 * (13 - frac.len());
    let bits = if lead == "0" {
        if frac_bits == 0 { 0 } else { frac_bits }
    } else {
        let biased = u64::try_from(exp + 1023).expect("biased exponent"); // lint: allow-literal(IEEE 754 binary64 exponent bias)
        (biased << 52) | frac_bits
    };
    let v = f64::from_bits(bits);
    if neg { -v } else { v }
}

fn unit(name: &str) -> TimeUnit {
    match name {
        "DAYS" => TimeUnit::Days,
        "HOURS" => TimeUnit::Hours,
        "MINUTES" => TimeUnit::Minutes,
        "SECONDS" => TimeUnit::Seconds,
        "MILLISECONDS" => TimeUnit::Milliseconds,
        "MICROSECONDS" => TimeUnit::Microseconds,
        "NANOSECONDS" => TimeUnit::Nanoseconds,
        other => panic!("unknown unit {other}"),
    }
}

fn signum(o: Ordering) -> i32 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

fn result(r: Result<String, RefsysError>) -> String {
    match r {
        Ok(v) => format!("ok:{v}"),
        Err(e) => format!("err:{}", e.java_kind()),
    }
}

fn field<T: ToString>(r: Result<T, RefsysError>) -> String {
    match r {
        Ok(v) => v.to_string(),
        Err(e) => format!("err:{}", e.java_kind()),
    }
}

// ------------------------------------------------------------------ time-offset

fn time_offset_result(op: &str, args: &[&str]) -> String {
    let i64_at = |k: usize| -> i64 { args[k].parse().expect("i64") };
    let off = |k: usize| dec_offset(args[k]);
    match op {
        "new" => result(Ok(enc_offset(TimeOffset::new(i64_at(0), i64_at(1))))),
        "from_double" => result(Ok(enc_offset(TimeOffset::from_f64(parse_java_hex(
            args[0],
        ))))),
        "from_unit" => result(Ok(enc_offset(TimeOffset::from_unit(
            i64_at(0),
            unit(args[1]),
        )))),
        "predicates" => {
            let t = off(0);
            result(Ok(format!(
                "{};{};{};{};{};{}",
                t.is_zero(),
                t.is_finite(),
                t.is_nan(),
                t.is_infinite(),
                t.is_positive_infinity(),
                t.is_negative_infinity()
            )))
        }
        "negate" => result(Ok(enc_offset(off(0).negate()))),
        "to_double" => result(Ok(java_hex(off(0).to_f64()))),
        "to_string" => result(Ok(enc_str(&off(0).to_text()))),
        "rounded_time" => result(Ok(off(0).rounded_time(unit(args[1])).to_string())),
        "rounded_offset" => result(Ok(enc_offset(
            off(0).rounded_offset(args[1].parse().expect("i32")),
        ))),
        "add" => result(Ok(enc_offset(off(0).add(off(1))))),
        "subtract" => result(Ok(enc_offset(off(0).subtract(off(1))))),
        "compare" => result(Ok(signum(off(0).compare(off(1))).to_string())),
        "equals" => result(Ok((off(0) == off(1)).to_string())),
        "multiply" => result(off(0).multiply(i64_at(1)).map(enc_offset)),
        "divide" => result(off(0).divide(args[1].parse().expect("i32")).map(enc_offset)),
        "sum" => {
            let terms: Vec<TimeOffset> = args.iter().map(|a| dec_offset(a)).collect();
            result(Ok(enc_offset(TimeOffset::sum(&terms))))
        }
        "linear" => {
            let terms: Vec<(i64, TimeOffset)> = args
                .chunks(2)
                .map(|p| (p[0].parse().expect("i64"), dec_offset(p[1])))
                .collect();
            result(TimeOffset::linear_combination(&terms).map(enc_offset))
        }
        "parse" => result(TimeOffset::parse(&dec_str(args[0])).map(enc_offset)),
        other => panic!("unknown time-offset op {other}"),
    }
}

// ------------------------------------------------------------------ date-components

fn enc_date(d: DateComponents) -> String {
    // Display must give the same text as to_text (Orekit's toString)
    if let Ok(t) = d.to_text() {
        assert_eq!(d.to_string(), t);
    }
    format!(
        "{};{};{};{};{};{};{};{};{};{}",
        d.year(),
        d.month(),
        d.day(),
        field(d.month_enum().map(month_name)),
        field(d.j2000_day()),
        field(d.mjd()),
        field(d.day_of_week()),
        field(d.day_of_year()),
        field(d.calendar_week()),
        field(d.to_text().map(|s| enc_str(&s)))
    )
}

fn epoch(name: &str) -> DateComponents {
    match name {
        "JULIAN_EPOCH" => DateComponents::JULIAN_EPOCH,
        "MODIFIED_JULIAN_EPOCH" => DateComponents::MODIFIED_JULIAN_EPOCH,
        "FIFTIES_EPOCH" => DateComponents::FIFTIES_EPOCH,
        "CCSDS_EPOCH" => DateComponents::CCSDS_EPOCH,
        "GALILEO_EPOCH" => DateComponents::GALILEO_EPOCH,
        "GPS_EPOCH" => DateComponents::GPS_EPOCH,
        "QZSS_EPOCH" => DateComponents::QZSS_EPOCH,
        "NAVIC_EPOCH" => DateComponents::NAVIC_EPOCH,
        "BEIDOU_EPOCH" => DateComponents::BEIDOU_EPOCH,
        "GLONASS_EPOCH" => DateComponents::GLONASS_EPOCH,
        "J2000_EPOCH" => DateComponents::J2000_EPOCH,
        "JAVA_EPOCH" => DateComponents::JAVA_EPOCH,
        "MAX_EPOCH" => DateComponents::MAX_EPOCH,
        "MIN_EPOCH" => DateComponents::MIN_EPOCH,
        other => panic!("unknown epoch {other}"),
    }
}

fn month_name(m: Month) -> &'static str {
    m.upper_case_name()
}

fn month_from_name(name: &str) -> Month {
    (1..=12)
        .filter_map(|n| Month::from_number(n).ok())
        .find(|m| m.upper_case_name() == name)
        .unwrap_or_else(|| panic!("unknown month {name}"))
}

fn date_components_result(op: &str, args: &[&str]) -> String {
    let int = |k: usize| -> i32 { args[k].parse().expect("i32") };
    match op {
        "epoch" => result(Ok(enc_date(epoch(args[0])))),
        "ymd" => result(DateComponents::new(int(0), int(1), int(2)).map(enc_date)),
        "ymd_enum" => result(
            DateComponents::from_month(int(0), month_from_name(args[1]), int(2)).map(enc_date),
        ),
        "offset_from" => {
            result(DateComponents::from_epoch_offset(epoch(args[0]), int(1)).map(enc_date))
        }
        "offset" => result(DateComponents::from_j2000_day(int(0)).map(enc_date)),
        "year_day" => result(DateComponents::from_year_day(int(0), int(1)).map(enc_date)),
        "week" => {
            result(DateComponents::from_week_components(int(0), int(1), int(2)).map(enc_date))
        }
        "parse" => result(DateComponents::parse(&dec_str(args[0])).map(enc_date)),
        "compare" => {
            let a = DateComponents::new(int(0), int(1), int(2)).expect("valid date");
            let b = DateComponents::new(int(3), int(4), int(5)).expect("valid date");
            result(a.compare(b).map(|o| format!("{};{}", signum(o), a == b)))
        }
        "month_get" => result(Month::from_number(int(0)).map(|m| {
            format!(
                "{};{};{};{};{};{};{};{}",
                month_name(m),
                m.number(),
                enc_str(m.upper_case_name()),
                enc_str(&m.lower_case_name()),
                enc_str(&m.capitalized_name()),
                enc_str(m.upper_case_abbreviation()),
                enc_str(&m.lower_case_abbreviation()),
                enc_str(&m.capitalized_abbreviation())
            )
        })),
        "month_parse" => result(Month::parse(&dec_str(args[0])).map(|m| month_name(m).to_owned())),
        other => panic!("unknown date-components op {other}"),
    }
}

// ------------------------------------------------------------------ the checks

/// The accepted divergences of the parity contract (Triage T-1, founder decision 2026-12-26,
/// "Reject, record divergence (Recommended)"): on these inputs Orekit accepts non-ASCII Unicode
/// digits and the port returns its documented error. Keyed by family, operation and decoded input.
const DIVERGENCES: [(&str, &str, &str, &str); 8] = [
    ("time-offset", "parse", "\u{0661}", "err:CANNOT_PARSE_DATA"),
    ("time-offset", "parse", "\u{0663}", "err:CANNOT_PARSE_DATA"),
    ("time-offset", "parse", "\u{ff11}", "err:CANNOT_PARSE_DATA"),
    (
        "time-offset",
        "parse",
        "1e\u{0663}",
        "err:CANNOT_PARSE_DATA",
    ),
    (
        "time-offset",
        "parse",
        "1.\u{0663}",
        "err:CANNOT_PARSE_DATA",
    ),
    (
        "date-components",
        "month_parse",
        "\u{0663}",
        "err:UNKNOWN_MONTH",
    ),
    (
        "date-components",
        "month_parse",
        "\u{0661}\u{0662}",
        "err:UNKNOWN_MONTH",
    ),
    (
        "date-components",
        "month_parse",
        "\u{ff15}",
        "err:UNKNOWN_MONTH",
    ),
];

/// The port's documented result for a row of an accepted divergence, if it is one.
fn divergence(family: &str, op: &str, args: &[&str]) -> Option<&'static str> {
    if !DIVERGENCES
        .iter()
        .any(|(f, o, _, _)| *f == family && *o == op)
    {
        return None;
    }
    let input = dec_str(args.first()?);
    DIVERGENCES
        .iter()
        .find(|(f, o, i, _)| *f == family && *o == op && *i == input)
        .map(|(_, _, _, want)| *want)
}

fn check_family(family: &str, prefix: &str, eval: fn(&str, &[&str]) -> String) {
    let text = corpus(family);
    let rows = rows(&text);
    let vectors = VectorSet::load_canonical().expect("vectors");
    let mut mismatches = 0_u32;
    let mut divergences = 0_u32;
    let mut shown = 0;
    for row in &rows {
        let mut parts = row.splitn(3, ',');
        let (op, args, want) = (
            parts.next().expect("op"),
            parts.next().expect("args"),
            parts.next().expect("result"),
        );
        let args: Vec<&str> = args.split(';').collect();
        let got = eval(op, &args);
        if let Some(documented) = divergence(family, op, &args) {
            // Orekit's value differs, and the port must give exactly its documented error
            if want != documented && got == documented {
                divergences += 1;
            } else {
                mismatches += 1;
                eprintln!(
                    "{family}: divergence row {op} want {documented} got {got} (oracle {want})"
                );
            }
            continue;
        }
        if got != want {
            mismatches += 1;
            if shown < 20 {
                shown += 1;
                eprintln!("{family}: {op},{} want {want} got {got}", args.join(";"));
            }
        }
    }
    let rows_vector = vectors.get(&format!("{prefix}-ROWS")).expect("rows vector");
    rows_vector
        .check(f64::from(u32::try_from(rows.len()).expect("row count")))
        .expect("row count matches the pinned corpus");
    vectors
        .get(&format!("{prefix}-DIVERGENCES"))
        .expect("divergence vector")
        .check(f64::from(divergences))
        .unwrap_or_else(|e| panic!("{family}: {divergences} divergence rows: {e}"));
    vectors
        .get(&format!("{prefix}-MISMATCHES"))
        .expect("mismatch vector")
        .check(f64::from(mismatches))
        .unwrap_or_else(|e| panic!("{family}: {mismatches} mismatching rows: {e}"));
}

/// Verifies: ORK-007
#[test]
fn time_offset_reproduces_the_orekit14_corpus() {
    check_family("time-offset", "ORK-REFSYS-TIME-OFFSET", time_offset_result);
}

/// Verifies: ORK-007
#[test]
fn date_components_and_month_reproduce_the_orekit14_corpus() {
    check_family(
        "date-components",
        "ORK-REFSYS-DATE-COMPONENTS",
        date_components_result,
    );
}

/// Verifies: ORK-007
#[test]
fn java_hex_round_trips_every_corpus_double() {
    // the decoder and encoder of the test itself must be inverse on the corpus inputs
    for row in rows(&corpus("time-offset")) {
        if let Some(rest) = row.strip_prefix("from_double,") {
            let field = rest.split(',').next().expect("arg");
            assert_eq!(java_hex(parse_java_hex(field)), field);
        }
    }
}
