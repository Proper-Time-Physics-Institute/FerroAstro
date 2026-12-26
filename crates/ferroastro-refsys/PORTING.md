<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# Porting notes: `ferroastro-refsys`

Reviewer notes for the Orekit 14.0 → Rust port of the reference-system classes (Orekit port lane,
[ADR-0021](../../docs/adr/0021-orekit-port.md); [OREKIT-PORT-PLAN.md](../../docs/strategy/OREKIT-PORT-PLAN.md)
O2–O4). The parity contract is in [PARITY-CONTRACT.md](PARITY-CONTRACT.md) and is not repeated
here. The format follows the [rewrite-rs/skills](https://github.com/rewrite-rs/skills) porting
skills (`port-to-rust`, `port-from-java`; BSD-3-Clause).

## Provenance and licence

- **Source:** Orekit 14.0 (Apache-2.0), tag `14.0`, commit
  `884e7fdd3d818bbc119f72964bc22e58d46bd685`, `src/main/java` only. Hipparchus was not read
  (ADR-0021 D-5), and no SOFA file was used.
- **Licence-grant check** (ADR-0021 §8, ORK-001): run on 2026-12-26 on the four files below with
  `tools/licence_grant_check.py --orekit-root <clone> --files <list>`. Result: "4 files, 0
  findings, 0 undecided, 0 listed for PORTING.md". Every file carries the plain Apache-2.0 grant
  to CS GROUP, none carries extra terms, and none is Hipparchus-based.
- **Headers:** every derived file keeps the copyright line of its Java header, verbatim, in an
  `SPDX-FileCopyrightText` line. It also has the institute line, `Apache-2.0`, the "Port of" line
  and the "Modified" line (ORK-002). `tests/ork002_attribution.rs` checks the headers, this table
  and `NOTICE`.

## Files

| Rust file | Java file | Change |
|---|---|---|
| `src/time/time_offset.rs` | `org/orekit/time/TimeOffset.java` | modified: translated from Java to Rust |
| `src/time/date_components.rs` | `org/orekit/time/DateComponents.java` | modified: translated from Java to Rust |
| `src/time/month.rs` | `org/orekit/time/Month.java` | modified: translated from Java to Rust |
| `src/fast_long_formatter.rs` | `org/orekit/utils/formatting/FastLongFormatter.java` | modified: translated from Java to Rust |

Not derived (the institute's own code): `src/lib.rs`, `src/error.rs`, `src/time/mod.rs`, and the
tests.

## Name mapping (ORK-006)

The same rows, in the same form, are in
[OREKIT-NAME-MAP.md](../../docs/strategy/OREKIT-NAME-MAP.md).

| Orekit 14.0 item | Java file (`src/main/java/org/orekit/…`) | Rust item | Crate | Module | Note |
|---|---|---|---|---|---|
| `DateComponents` | `time/DateComponents.java` | `time::DateComponents` | `ferroastro-refsys` | `time` | |
| `DateComponents(int)`, `DateComponents(DateComponents, int)` | `time/DateComponents.java` | `time::DateComponents::from_j2000_day`, `from_epoch_offset` | `ferroastro-refsys` | `time` | `Result` |
| `DateComponents(int, int)` | `time/DateComponents.java` | `time::DateComponents::from_year_day` | `ferroastro-refsys` | `time` | `Result` |
| `DateComponents(int, int, int)`, `DateComponents(int, Month, int)` | `time/DateComponents.java` | `time::DateComponents::new`, `from_month` | `ferroastro-refsys` | `time` | `Result` |
| `DateComponents.JULIAN_EPOCH` … `MIN_EPOCH`, `JD_TO_MJD` | `time/DateComponents.java` | `time::DateComponents::JULIAN_EPOCH` … `MIN_EPOCH`, `JD_TO_MJD` | `ferroastro-refsys` | `time` | |
| `DateComponents.compareTo`, `equals`, `toString` | `time/DateComponents.java` | `time::DateComponents::compare`, `==`, `to_text` | `ferroastro-refsys` | `time` | |
| `DateComponents.createFromWeekComponents`, `parseDate` | `time/DateComponents.java` | `time::DateComponents::from_week_components`, `parse` | `ferroastro-refsys` | `time` | `Result` |
| `DateComponents.getJ2000Day`, `getMJD`, `getCalendarWeek`, `getDayOfWeek`, `getDayOfYear` | `time/DateComponents.java` | `time::DateComponents::j2000_day`, `mjd`, `calendar_week`, `day_of_week`, `day_of_year` | `ferroastro-refsys` | `time` | `Result` |
| `DateComponents.getYear`, `getMonth`, `getMonthEnum`, `getDay` | `time/DateComponents.java` | `time::DateComponents::year`, `month`, `month_enum`, `day` | `ferroastro-refsys` | `time` | |
| `FastLongFormatter` | `utils/formatting/FastLongFormatter.java` | crate-private `fast_long_formatter::FastLongFormatter` | `ferroastro-refsys` | `fast_long_formatter` | not public |
| `Month` | `time/Month.java` | `time::Month` | `ferroastro-refsys` | `time` | |
| `Month.getNumber`, `getMonth(int)`, `parseMonth` | `time/Month.java` | `time::Month::number`, `from_number`, `parse` | `ferroastro-refsys` | `time` | `Result` |
| `Month.getUpperCaseName` … `getCapitalizedAbbreviation` | `time/Month.java` | `time::Month::upper_case_name` … `capitalized_abbreviation` | `ferroastro-refsys` | `time` | |
| `TimeOffset` | `time/TimeOffset.java` | `time::TimeOffset` | `ferroastro-refsys` | `time` | |
| `TimeOffset(TimeOffset...)` | `time/TimeOffset.java` | `time::TimeOffset::sum` | `ferroastro-refsys` | `time` | |
| `TimeOffset(double)` | `time/TimeOffset.java` | `time::TimeOffset::from_f64` | `ferroastro-refsys` | `time` | |
| `TimeOffset(long, TimeOffset)` | `time/TimeOffset.java` | `time::TimeOffset::scaled` | `ferroastro-refsys` | `time` | `Result` |
| `TimeOffset(long, TimeOffset, …)` (2 to 5 pairs) | `time/TimeOffset.java` | `time::TimeOffset::linear_combination` | `ferroastro-refsys` | `time` | `Result` |
| `TimeOffset(long, TimeUnit)` | `time/TimeOffset.java` | `time::TimeOffset::from_unit` | `ferroastro-refsys` | `time` | |
| `TimeOffset(long, long)` | `time/TimeOffset.java` | `time::TimeOffset::new` | `ferroastro-refsys` | `time` | |
| `TimeOffset.ZERO` … `POSITIVE_INFINITY`, `NaN` | `time/TimeOffset.java` | `time::TimeOffset::ZERO` … `POSITIVE_INFINITY`, `NAN` | `ferroastro-refsys` | `time` | |
| `TimeOffset.add`, `subtract`, `negate` | `time/TimeOffset.java` | `time::TimeOffset::add`, `subtract`, `negate` | `ferroastro-refsys` | `time` | |
| `TimeOffset.compareTo`, `equals`, `toString` | `time/TimeOffset.java` | `time::TimeOffset::compare`, `==`, `to_text` | `ferroastro-refsys` | `time` | |
| `TimeOffset.getRoundedTime`, `getRoundedOffset` | `time/TimeOffset.java` | `time::TimeOffset::rounded_time`, `rounded_offset` | `ferroastro-refsys` | `time` | |
| `TimeOffset.getSeconds`, `getAttoSeconds`, `toDouble` | `time/TimeOffset.java` | `time::TimeOffset::seconds`, `atto_seconds`, `to_f64` | `ferroastro-refsys` | `time` | |
| `TimeOffset.isZero`, `isFinite`, `isNaN`, `isInfinite`, `isPositiveInfinity`, `isNegativeInfinity` | `time/TimeOffset.java` | `time::TimeOffset::is_zero`, `is_finite`, `is_nan`, `is_infinite`, `is_positive_infinity`, `is_negative_infinity` | `ferroastro-refsys` | `time` | |
| `TimeOffset.multiply`, `divide` | `time/TimeOffset.java` | `time::TimeOffset::multiply`, `divide` | `ferroastro-refsys` | `time` | `Result` |
| `TimeOffset.parse` | `time/TimeOffset.java` | `time::TimeOffset::parse` | `ferroastro-refsys` | `time` | `Result` |
| `TimeUnit` (Java) | `time/TimeOffset.java` | `time::TimeUnit` | `ferroastro-refsys` | `time` | Java type, as used by `TimeOffset` |

## Errors

Orekit exceptions become `RefsysError` with codes FA-E1700–FA-E1712 (the range FA-E1700–FA-E1799
in `ferroastro-core`'s table). `RefsysError::java_kind` names the Orekit message (or Java exception)
so that the corpus compares error kinds.

`DateComponents(int)` cannot throw an Orekit exception, but Java's wrapped 32-bit day counts can
index outside the month tables. Java would then throw `ArrayIndexOutOfBoundsException`, so the
port returns `IndexOutOfBounds` instead of panicking. No corpus input reaches it. The getters that
build neighbouring dates (`calendar_week`, `day_of_year`) return the errors Orekit throws at
`MIN_EPOCH`.

## Java semantics kept on purpose (ADR-0021 §10)

- **Wrap-around:** 64-bit (`TimeOffset`) and 32-bit (`DateComponents`) two's-complement
  wrap-around, so that the corpus rows at the extreme epochs match. For example, the MJD of
  `MAX_EPOCH` is negative, as in Orekit.
- **Rounding and casts:** Java's `Math.round` (ties towards +∞), `Math.rint` (ties to even) and its
  saturating double-to-long casts.
- **Parsing:** `TimeOffset.parse` walks UTF-16 code units as Java does.

## Known domain difference (pending triage)

Java's `Character.isDigit` (in `TimeOffset.parse`) and `Integer.parseInt` (in `Month.parseMonth`)
accept non-ASCII Unicode decimal digits. The port accepts ASCII digits only, so such inputs give
`CANNOT_PARSE_DATA` or `UNKNOWN_MONTH` where Orekit returns a value. This is a narrowed input
domain (an unacceptable difference under the contract, §3) that no corpus row exercises.
`DateComponents.parseDate` is not affected, because its regular expressions use ASCII `\d`.
Triage outcome (2) or (3) is the contract owner's decision; it is not yet taken.

## Measurement

`tests/ork007_corpus.rs` runs every row of both families and records zero mismatching rows:

| Family | Rows | Mismatches |
|---|---:|---:|
| time-offset | 6 679 | 0 |
| date-components | 6 201 | 0 |

Mutants of the port checked against the corpus on 2026-12-26:

- **Killed:**
  - the leap-year month formula constant;
  - `Math.round` ties;
  - the 19-digit parse guard;
  - running-sum normalization;
  - the multiplication overflow check;
  - the division remainder;
  - `toDouble`'s half-second branch;
  - the comparison of infinities;
  - the rounded-offset clamp;
  - the unit overflow limit;
  - attosecond digit dropping;
  - the week-1 Monday offset;
  - the 363-day week guard;
  - the Julian/proleptic switch;
  - the year sign in `parseDate`;
  - `Month.parseMonth`'s error mapping;
  - zero padding of negative years.
- **Equivalent:**
  - `rint` replaced by `round`: both give the same pair, the half is carried either way.
  - The `day < 5` test of `getJ2000Day` raised to `day < 6`: 1582-10-05 is not a valid date, so it
    never reaches that test.
