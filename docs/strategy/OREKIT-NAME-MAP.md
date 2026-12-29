<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Orekit name map (O-lane index)

The lane-wide name-mapping index of the Orekit port ([ADR-0021](../adr/0021-orekit-port.md) D-6
and §10; requirement ORK-006; phase O0 of [OREKIT-PORT-PLAN.md](OREKIT-PORT-PLAN.md)). The port
uses idiomatic Rust names and chooses its own module tree, so this index tells an Orekit user where
each ported Orekit class and public method went.

**Source of truth.** Each port crate's `PORTING.md` holds the mapping table for that crate. This
file collects the same rows for the whole lane. A PR that adds, renames or removes a row in a
crate's `PORTING.md` makes the same change here (ORK-006).

**State (2026-12-26):** one port crate, `ferroastro-refsys` (O2, first unit).

## Crates

One row per port crate, added by the crate's first PR (ADR-0021 §4, phase 1).

| Crate | Phases | `PORTING.md` | Rows |
|---|---|---|---:|
| `ferroastro-refsys` | O2, O3, O4 | [crates/ferroastro-refsys/PORTING.md](../../crates/ferroastro-refsys/PORTING.md) | 29 |

## Index

One row per ported Orekit class or public method. Rows are sorted by Orekit class, then member.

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

Column rules:

* **Orekit 14.0 item:** `Class` for a type, `Class.method` for a public method, `Class.CONSTANT` for
  a public constant. An overloaded method is one row per overload, with its parameter types in
  parentheses.
* **Java file:** the path below `src/main/java/org/orekit/`, for example `time/AbsoluteDate.java`.
* **Rust item:** the public path inside the crate, for example `time::AbsoluteDate::shifted_by`.
* **Note:** one of the mapping rules of ADR-0021 §10 when it applies, in these words:
  `Field twin` (a `Field*` class and its `double` twin map to one generic item, and both Orekit
  names get a row with the same Rust item), `Result` (an Orekit exception became an error
  variant; give the `FA-Exxxx` code), `enum` or `trait` (a class hierarchy became an enum or a
  trait), `context` (a `DataContext` default became an explicit context argument), `run-time
  frame` (the item uses the run-time frame tree), `wraps <crate>` (the port wraps an existing
  FerroAstro crate, ADR-0021 §6), or `not ported` with the reason (dead code, Java-only
  infrastructure, or a data family not approved under ORK-005).
