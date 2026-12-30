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
  and `NOTICE`: the shared detector of `ferroastro-testdata` first, then the `NOTICE` section
  "Third-party code: Orekit 14.0", compared byte for byte with a text held in the test (its prose
  and Orekit's quoted `NOTICE.txt`), with its "Derived crates:" list checked against the crates
  the shared detector finds, because the shared detector asks that section for four tokens only. The gaps that remain in the shared detector are listed in that test's module
  documentation: a derived file with neither its header nor a comment naming Orekit next to a
  porting phrase is not found; any mention of "orekit" in `PORTING.md` or `PARITY-CONTRACT.md`
  makes a port crate; its section bounds follow the first occurrence of the heading text; its
  tokens are substring matches; and its Hipparchus check excludes one notice by one name.
- **Workspace check:** the PR that added this crate (#121) also updated the module documentation of
  `crates/ferroastro-testdata/tests/ork002_workspace.rs`, which no longer says that the workspace
  holds no derived file; its assertions did not change.
- **ferro-fidelity pins** (ORK-009): this unit depends on no ferro-fidelity crate.
  `tests/ork009_ferro_fidelity_pins.rs` follows the crate's non-dev dependencies, through
  workspace crates, and requires every ferro-fidelity dependency it reaches to be pinned to a full
  commit that this file names. It also fails on a root `[patch]` or `[replace]` entry that could
  redirect a ferro-fidelity dependency to a branch or a path.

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

**Unreachable variants, kept so that no index or format can panic:**
- `IndexOutOfBounds` (FA-E1712) mirrors Java's array bound check in the month tables. The refuting
  check of 2026-12-26 ran `from_j2000_day` on all 2³² `i32` offsets, and every result was a valid
  date that formats and converts back. So this error never occurs, and the `Result` of
  `j2000_day`, `mjd`, `day_of_week`, `to_text` and `compare` is always `Ok` for a constructed date.
  `tests/date_components_sweep.rs` keeps that check: for each offset, `from_j2000_day` is `Ok`
  and gives the date that calendar rules written out in the test give for that offset (Julian to
  1582-10-04, Gregorian from 1582-10-15, astronomical years, month lengths and leap years per
  calendar, independent of `DateComponents`), the date converts back to the offset, and `mjd`,
  `day_of_week` (1 to 7), `month_enum`, `to_text` and `compare` are `Ok`.
  The PR tier runs every 256th offset plus 800 offsets on each side of the extremes and the
  calendar switch points; the full sweep of all 2³² offsets is the `#[ignore]`d
  `nightly_from_j2000_day_every_i32_offset_is_a_valid_date`, run with
  `cargo nextest run -p ferroastro-refsys --cargo-profile release --profile nightly --run-ignored only`
  (about 75 s on 32 threads with the independent calendar check, 2026-12-29; it passed). Nothing
  runs it on a schedule: by the repository's policy, long tests are started by hand (the manual
  CI `long` job or `tools/run_long_local.sh`).
- `WidthExceeded` (FA-E1711) cannot be reached from the public API either.

The getters that build neighbouring dates (`calendar_week`, `day_of_year`) return the errors Orekit
throws at `MIN_EPOCH`.

## Java semantics kept on purpose (ADR-0021 §10)

- **Wrap-around:** 64-bit (`TimeOffset`) and 32-bit (`DateComponents`) two's-complement
  wrap-around, so that the corpus rows at the extreme epochs match. For example, the MJD of
  `MAX_EPOCH` is negative, as in Orekit.
- **Rounding and casts:** Java's `Math.round` (ties towards +∞), `Math.rint` (ties to even) and its
  saturating double-to-long casts.
- **Parsing:** `TimeOffset.parse` walks UTF-16 code units as Java does.

## Accepted divergence: non-ASCII Unicode digits (Triage T-1)

**Founder decision, 2026-12-26, quoted:** "Reject, record divergence (Recommended)".

Java's `Character.isDigit` (in `TimeOffset.parse`) and `Integer.parseInt` (in `Month.parseMonth`)
accept non-ASCII Unicode decimal digits. `TimeOffset.parse` then decodes them as their code point
minus '0', so U+0661 reads as 1 585 s.

The port keeps ASCII-only parsing, a deliberate fix of that defect. It returns
`CANNOT_PARSE_DATA` or `UNKNOWN_MONTH` on those inputs.

The corpus pins Orekit's behaviour on 5 `time-offset` and 3 `date-components` rows, and
`tests/ork007_corpus.rs` expects the port's error on exactly those rows (`DIVERGENCES`). The
counts are registered as `ORK-REFSYS-TIME-OFFSET-DIVERGENCES` and
`ORK-REFSYS-DATE-COMPONENTS-DIVERGENCES`. `PARITY-CONTRACT.md` has the full record.

`DateComponents.parseDate` is not affected: its regular expressions use ASCII `\d`, and both
sides refuse Unicode digits there.

## Measurement

`tests/ork007_corpus.rs` runs every row of both families:

| Family | Rows | Mismatches | Accepted divergences (T-1) |
|---|---:|---:|---:|
| time-offset | 6 753 | 0 | 5 |
| date-components | 7 095 | 0 | 3 |

The same test checks that `Display` gives the text of `to_text` for every `TimeOffset` and every
date in the corpus.

**Mutants.** `tools/refsys_mutants.py` holds the mutant list, one exact text replacement each.
Running `uv run python refsys_mutants.py` from `tools/` reproduces it. On 2026-12-26, 28 of 30
were killed. The two that survived are equivalent:

- **`rint` replaced by `round` in `TimeOffset(double)`.** Both give the same seconds and
  attoseconds pair, because the half second is carried either way.
- **`day < 5` raised to `day < 6` in `getJ2000Day`.** 1582-10-05 is not a valid date, so no valid
  date reaches that test.

The refuting check of 2026-12-26 also compared the port with the oracle on about 180 000 random
inputs outside the corpus and found no difference other than T-1.
