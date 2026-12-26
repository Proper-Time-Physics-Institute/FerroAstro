<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# Parity contract: `ferroastro-refsys` against Orekit 14.0

This is the standing agreement the corpus tests enforce for `ferroastro-refsys`, the first port
crate of the Orekit lane ([ADR-0021](../../../adr/0021-orekit-port.md) §5, ORK-003). It is merged,
with its pre-registered vectors, before the crate's first Rust code (ORK-003).

**Where this file lives.** It sits here and not in `crates/ferroastro-refsys/`, because the ORK-002
attribution test treats any crate whose `PARITY-CONTRACT.md` names Orekit as a port crate. A port
crate must hold derived files and its attribution test, and the first PR adds no code. The PR that
adds the crate's first Rust file moves this file into the crate with `git mv`, so its history stays
visible.

The format follows `crates/ferroastro-erfa/PARITY-CONTRACT.md`. That in turn follows the
`port-to-rust` skill of [rewrite-rs/skills](https://github.com/rewrite-rs/skills) (BSD-3-Clause):
the four questions and the triage rule.

## Source and end state

- **Source implementation:** Orekit 14.0 (Apache-2.0), tag `14.0`, commit
  `884e7fdd3d818bbc119f72964bc22e58d46bd685`. Code is ported only from Orekit's own Java sources
  under `src/main/java` (ADR-0021 §8). Hipparchus is never read or ported (D-5). No SOFA file is
  used.
- **Runnable source used for comparison:** the same Orekit 14.0 jar, run by the
  `ci/oracles/orekit14` runner (ORK-004). The corpus therefore compares two implementations, not
  an implementation against documentation.
- **End state: A (replacement).** A standalone Rust crate. Orekit remains only as the oracle inside
  its image.

## Seam of the first unit (ADR-0021 §4 phase 1)

The founder decided on 2026-12-26, answering "Start no-interp parts (Recommended)", that the first
O2 unit is the date and duration types, which need no ferro-fidelity numerics.

| Orekit 14.0 class (`src/main/java/org/orekit/…`) | Rust item (proposed) | Dependencies taken | Cycle edges broken |
|---|---|---|---|
| `time/TimeOffset.java` | `time::TimeOffset` | `utils/formatting/FastLongFormatter.java` (decimal formatting only, as a private helper) | none |
| `time/DateComponents.java` | `time::DateComponents` | `FastLongFormatter`, `time/Month.java` | none |
| `time/Month.java` | `time::Month` | none | none |

Orekit's exceptions map to one error enum with stable codes, in a new range FA-E1700–FA-E1799 for
`ferroastro-refsys` (ADR-0021 §10). Error message text is not part of parity. Java's `TimeUnit`
argument maps to a Rust enum of the seven units. The `Serializable` and `hashCode` contracts are
Java plumbing and are not ported.

## The four questions

1. **Unit of parity.** Each public Rust item above is fed the recorded input of one corpus row and
   compared with the recorded output of the matching Orekit call. Every public constructor and
   method has rows, including `DateComponents(DateComponents, int)` (`offset_from`, with Java's
   wrap-around past the extreme epochs) and `DateComponents(int, Month, int)` (`ymd_enum`), and every
   date row also records the `Month` enum. The oracle image pins Java's default locale to `en_US`,
   because `Month`'s lower-case and capitalized names follow it. The families are
   `ci/corpus/orekit14/orekit14-time-offset.csv` and `orekit14-date-components.csv`. Each row is
   `op,args,result`, and the grammar is in `ci/oracles/orekit14/RefsysTime.java`.
2. **Acceptable differences (closed list).**
   - (a) Error message text, where the error kind matches.
   - (b) Names and module paths, which `PORTING.md` maps.
   - (c) Java plumbing that is not ported: `Serializable`, `hashCode`, the variadic constructors
     (a slice in Rust), and the five overloads of the linear-combination constructor (one function
     taking a slice of pairs).

   Nothing else is acceptable without a dated normalization recorded here.
3. **Unacceptable differences.**
   - Any differing output field: TimeOffset seconds and attoseconds, the special-value encodings,
     calendar fields, J2000 day, MJD, day of week, day of year, calendar week, month enum, a
     formatted string, a comparison sign, or an equality.
   - An error where Orekit returns a value, or a value where Orekit errs.
   - A different error kind.
   - A narrowed or widened input domain.

   Java's 32- and 64-bit two's-complement wrap-around is part of the observable behaviour at the
   extreme epochs (the MJD of `MAX_EPOCH`, for example), so the port reproduces it.
4. **Measurement.**
   - **Corpus.** The two families above have 6 753 and 7 095 rows. Their data rows are pinned by
     SHA-256 and row count in `tests/vectors/orekit14-refsys.toml`.
   - **Denominator.** Every row is compared.
   - **Reported quantity.** The number of mismatching rows, registered as 0 with no tolerance
     (exact class, ADR-0021 §5) in `ORK-REFSYS-TIME-OFFSET-MISMATCHES` and
     `ORK-REFSYS-DATE-COMPONENTS-MISMATCHES`, apart from the accepted divergences of Triage T-1,
     whose counts are registered separately.
   - **Where it is reported.** `PORTING.md` reports the measured count when the crate lands.

## Triage

Outcomes (2) "Orekit is wrong" and (3) "out of scope" of ADR-0021 §5 are decisions of the contract
owner, the maintainer through the reviewer route. Each is recorded here with a date and a reason.

### T-1 (2026-12-26): non-ASCII Unicode digits, outcome (2), accepted divergence

- **Founder decision, quoted:** "Reject, record divergence (Recommended)".
- **What Orekit does.**
  - `TimeOffset.parse` uses `Character.isDigit` and then `c - '0'`, so a Unicode decimal digit
    reads as its code point minus 48: U+0661 is 1 585 s, U+FF11 is 65 249 s, `1e٣` is +∞.
  - `Month.parseMonth` uses `Integer.parseInt`, which reads Unicode digits correctly: `٣` is March.
- **What the port does.** It keeps ASCII-only parsing, a deliberate fix of the `TimeOffset` defect,
  and returns its documented error:
  - `CANNOT_PARSE_DATA` from `TimeOffset::parse`;
  - `UNKNOWN_MONTH` from `Month::parse`.
- **Rows.** The corpus pins Orekit's result for each such input:
  - `time-offset` `parse`: U+0661, U+0663, U+FF11, `1e` U+0663, `1.` U+0663 (5 rows);
  - `date-components` `month_parse`: U+0663, U+0661 U+0662, U+FF15 (3 rows).

  The vectors `ORK-REFSYS-TIME-OFFSET-DIVERGENCES` (5) and `ORK-REFSYS-DATE-COMPONENTS-DIVERGENCES`
  (3) register the count. On these rows the corpus test expects the port's error, not Orekit's
  value. Any other difference is a mismatch.
- **Unaffected.** `DateComponents.parseDate`: its regular expressions use ASCII `\d`, so both sides
  refuse Unicode digits, and the corpus has rows that show it.

## Independence

For this crate the Orekit oracle is a parity oracle: it shows that the port reproduces Orekit, not
that Orekit is right. The calendar is independently checked against FerroAstro's own time evidence
(`ferroastro-time`, pyerfa) when the time scales land in a later O2 unit (ORK-007 notes).
