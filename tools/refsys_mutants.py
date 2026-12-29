# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Mutants of ferroastro-refsys, run against its ORK-007 corpus test (PORTING.md, Measurement).

Each mutant is one exact text replacement in the crate's source. The script applies it, runs
``cargo test -p ferroastro-refsys --test ork007_corpus`` and restores the file, so the mutant
list in PORTING.md can be reproduced: ``uv run python refsys_mutants.py`` from ``tools/``.
A mutant whose old text no longer matches exactly once is reported as not applied.
"""

from __future__ import annotations

import pathlib
import subprocess
import sys

CRATE = pathlib.Path(__file__).resolve().parents[1] / "crates" / "ferroastro-refsys"
T, D, M, F = (
    "src/time/time_offset.rs",
    "src/time/date_components.rs",
    "src/time/month.rs",
    "src/fast_long_formatter.rs",
)
MUTANTS = [
    ("leap month constant", D, "Self::Leap => 313,", "Self::Leap => 314,"),
    ("Math.round ties", T, "let r = if x - f >= 0.5", "let r = if x - f > 0.5"),
    ("19-digit parse guard", T, "if digits_before > 19", "if digits_before > 20"),
    ("running-sum countdown off", T, "self.count_down -= 1;", "self.count_down -= 0;"),
    (
        "COUNT_DOWN_MAX 9 -> 10",
        T,
        "const COUNT_DOWN_MAX: u32 = 9;",
        "const COUNT_DOWN_MAX: u32 = 10;",
    ),
    ("multiply overflow check", T, "ps1.wrapping_div(SPLIT) != 0", "ps1.wrapping_div(SPLIT) > 1"),
    ("divide remainder", T, "let r_k = ATTOS_IN_SECOND - s_k * q;", "let r_k = 0;"),
    (
        "toDouble half-second branch",
        T,
        "if self.atto_seconds > ATTOS_IN_HALF_SECOND",
        "if self.atto_seconds >= ATTOS_IN_HALF_SECOND",
    ),
    (
        "rounded-offset clamp",
        T,
        "let index = 18_i32.wrapping_sub(fraction_digits).clamp(0, 18);",
        "let index = 18_i32.wrapping_sub(fraction_digits).clamp(1, 18);",
    ),
    (
        "unit limit formula",
        T,
        "let limit = (i64::MAX - seconds_per_unit / 2) / seconds_per_unit;",
        "let limit = i64::MAX / seconds_per_unit;",
    ),
    ("unit limit lower bound < -> <=", T, "if time < -limit {", "if time <= -limit {"),
    ("unit limit upper bound > -> >=", T, "} else if time > limit {", "} else if time >= limit {"),
    (
        "attosecond digit dropping",
        T,
        "while digits_after + exponent > DIGITS_ATTOS",
        "while digits_after + exponent > DIGITS_ATTOS + 1",
    ),
    (
        "underflow branch >= -> >",
        T,
        "attoseconds = if exponent - DIGITS_ATTOS >= SCALING.len() {",
        "attoseconds = if exponent - DIGITS_ATTOS > SCALING.len() {",
    ),
    (
        "infinity compare",
        T,
        "            } else if other.is_negative_infinity() {\n                Ordering::Greater",
        "            } else if other.is_negative_infinity() {\n                Ordering::Less",
    ),
    ("rint -> round (expected equivalent)", T, "time.round_ties_even()", "time.round()"),
    ("week-1 Monday offset", D, "let offset_to_monday = 4 - ", "let offset_to_monday = 3 - "),
    ("363-day week guard", D, "days_since_first_monday > 363", "days_since_first_monday > 364"),
    ("Julian/proleptic switch", D, "if offset > -730_122", "if offset > -730_121"),
    (
        "Gregorian 400-year rule",
        D,
        "Self::Gregorian => year % 4 == 0 && (year % 400 == 0 || year % 100 != 0),\n"
        "        }\n    }\n}",
        "Self::Gregorian => year % 4 == 0 && (year % 400 == 1 || year % 100 != 0),\n"
        "        }\n    }\n}",
    ),
    (
        "getJ2000Day day<5 -> day<6 (expected equivalent)",
        D,
        "self.month < 11 && self.day < 5",
        "self.month < 11 && self.day < 6",
    ),
    (
        "parseDate year sign dropped",
        D,
        "let start = usize::from(b.first() == Some(&b'-'));\n    let digits",
        "let start = 0;\n    let digits",
    ),
    (
        "parseDate accepts a leading +",
        D,
        "let start = usize::from(b.first() == Some(&b'-'));\n    let digits",
        "let start = usize::from(matches!(b.first(), Some(&b'-' | &b'+')));\n    let digits",
    ),
    (
        "parseInt wraps instead of refusing",
        D,
        "    let v = if negative { -v } else { v };\n"
        "    i32::try_from(v).map_err(|_| RefsysError::NumberFormat)",
        "    let v = if negative { -v } else { v };\n"
        "    #[allow(clippy::cast_possible_truncation)]\n    Ok(v as i32)",
    ),
    (
        "dashed ordinal only 4-digit years",
        D,
        "        if let Some((y, rest @ [a, c, d])) = split_signed_any(b) {",
        "        if let Some((y, rest @ [a, c, d])) = split_signed_4(b) {",
    ),
    (
        "epoch offset ignores epoch",
        D,
        "Self::from_j2000_day(epoch.j2000_day()?.wrapping_add(offset))",
        "Self::from_j2000_day(offset)",
    ),
    (
        "month_enum off by one",
        D,
        "Month::from_number(self.month)\n",
        "Month::from_number(self.month % 12 + 1)\n",
    ),
    (
        "Month.parseMonth error mapping",
        M,
        "Err(_) => Err(RefsysError::UnknownMonth)",
        "Err(e) => Err(e)",
    ),
    ("Month trim", M, "s.trim_matches(|c: char| c <= ' ')", "s.trim_matches(|c: char| c == ' ')"),
    (
        "zero padding of negatives",
        F,
        "digits.len() < self.width.saturating_sub(1)",
        "digits.len() < self.width",
    ),
]


def corpus_test_passes() -> bool:
    """Whether the ORK-007 corpus test passes on the crate as it is on disk."""
    cmd = ["cargo", "test", "-q", "-p", "ferroastro-refsys", "--test", "ork007_corpus"]
    # fixed argument list: cargo and this repository's crate
    done = subprocess.run(cmd, cwd=CRATE, capture_output=True, text=True, check=False)  # noqa: S603
    return done.returncode == 0


def main() -> int:
    """Run every mutant; return 1 if the baseline fails or a non-equivalent mutant survives."""
    if not corpus_test_passes():
        print("baseline fails", file=sys.stderr)
        return 1
    status = 0
    for name, rel, old, new in MUTANTS:
        path = CRATE / rel
        text = path.read_text(encoding="utf-8")
        if text.count(old) != 1:
            print(f"NOT APPLIED ({text.count(old)} matches): {name}")
            status = 1
            continue
        try:
            path.write_text(text.replace(old, new), encoding="utf-8")
            survived = corpus_test_passes()
        finally:
            path.write_text(text, encoding="utf-8")
        print(("SURVIVED " if survived else "killed   ") + name, flush=True)
        if survived and "expected equivalent" not in name:
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
