// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 attribution checks for the Orekit port lane (ADR-0021 §8): the template that every
//! port crate's attribution test calls, and the workspace check that runs today.
//!
//! **Port crates.** A crate is a port crate when its `PORTING.md` or `PARITY-CONTRACT.md` names
//! Orekit. A port crate must hold at least one derived file and must have the attribution test
//! `tests/ork002_attribution.rs` ([`PORT_CRATE_TEST_TEMPLATE`]). A derived file in any other crate
//! is an error: upstream-derived code belongs in the port lane only (AGENTS.md rule 7).
//!
//! **Derived files.** Every `.rs` file of every crate is scanned, not only `src/`. A file counts
//! as derived when any comment line names an upstream Java path (Orekit's Java source root
//! followed by a file), when a doc line names the upstream project together with a porting phrase, or, in
//! a port crate, when it carries an `SPDX-FileCopyrightText` line of a holder other than the institute.
//! Fenced code in the docs exempts nothing. A derived file must open with the header of
//! [`HEADER_TEMPLATE`], all in the leading comment block, in that order, with exactly one "Port
//! of" line, a dated institute line and a non-empty "Modified:" line.
//!
//! **Named files** (ADR-0021 §8): the eight Orekit files with an Apache Software Foundation
//! header keep "The Apache Software Foundation" as a holder; `OceanLoading.java` carries the IERS
//! notice, says it is not IERS Conventions software and is not endorsed by the IERS Conventions
//! Center, and has a licence expression beyond Apache-2.0; `Laas2015.java` carries the "2019 Romain
//! Serra" line and `Apache-2.0 AND MIT` (or a `LicenseRef-*`). A file derived from a
//! Hipparchus-based Orekit file ([`is_hipparchus_based`]) repeats the Orekit file's statement on a
//! `//! Hipparchus:` line; a file directly in `propagation/events` that is neither listed nor a
//! detector needs that line too, either with the statement or saying why it is not in the
//! low-level layer ([`needs_hipparchus_classification`]).
//!
//! **`PORTING.md`** has, for each derived file, one line naming the Rust file (relative to the
//! crate), its full upstream path (as in the Port line, from the `org` package down) and the
//! word "modified" ([`PORTING_ROW_TEMPLATE`]).
//!
//! **NOTICE** has the Orekit section exactly when derived code exists, with the tag 14.0, commit
//! `884e7fd`, the CS GROUP holder and every port crate's name; and the Hipparchus section exactly
//! when a Hipparchus-based derived file exists, with Hipparchus 5.0, commit `3d74532`, the three
//! pertinent notices, every such file's path, and no Ulf Adams notice.

use std::fs;
use std::path::{Path, PathBuf};

// REUSE-IgnoreStart (template and searched-for text, not this file's copyright or licence)
/// The header every derived file opens with (ADR-0021 §8, "Per-file provenance"). The first line
/// is repeated once per Copyright line of the Java header, verbatim.
pub const HEADER_TEMPLATE: &str = concat!(
    "// SPDX-FileCopyrightText: <each Copyright line of the Java header, verbatim>\n",
    "// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute\n",
    "// SPDX-License-Identifier: Apache-2.0\n",
    "//! Port of Orekit 14.0 `src/main/java/org/orekit/<path>.java`.\n",
    "//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.\n",
);

/// The attribution test each port crate copies to `tests/ork002_attribution.rs`, with
/// `ferroastro-testdata` as a dev-dependency.
pub const PORT_CRATE_TEST_TEMPLATE: &str = concat!(
    "// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute\n",
    "// SPDX-License-Identifier: Apache-2.0\n",
    "//! ORK-002 attribution checks for this port crate (ADR-0021 §8).\n",
    "\n",
    "use ferroastro_testdata::ork_attribution::{check_crate, check_workspace_notice};\n",
    "use std::path::Path;\n",
    "\n",
    "/// Verifies: ORK-002\n",
    "#[test]\n",
    "fn every_derived_file_carries_its_orekit_attribution() {\n",
    "    let krate = Path::new(env!(\"CARGO_MANIFEST_DIR\"));\n",
    "    if let Err(p) = check_crate(&krate.join(\"../..\"), krate) {\n",
    "        panic!(\"{p:#?}\");\n",
    "    }\n",
    "}\n",
    "\n",
    "/// Verifies: ORK-002\n",
    "#[test]\n",
    "fn notice_carries_the_orekit_sections_exactly_when_due() {\n",
    "    let root = Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"../..\");\n",
    "    if let Err(p) = check_workspace_notice(&root) {\n",
    "        panic!(\"{p:#?}\");\n",
    "    }\n",
    "}\n",
);

/// One `PORTING.md` row for a derived file.
pub const PORTING_ROW_TEMPLATE: &str =
    "| `src/<module>.rs` | `org/orekit/<path>.java` | modified: translated from Java to Rust |";

const COPYRIGHT_PREFIX: &str = "// SPDX-FileCopyrightText: ";
const LICENCE_PREFIX: &str = "// SPDX-License-Identifier: ";
// REUSE-IgnoreEnd
const INSTITUTE: &str = "Proper-Time Physics Institute";
const PORT_PREFIX: &str = "//! Port of Orekit 14.0 `src/main/java/org/orekit/";
const PORT_SUFFIX: &str = ".java`.";
const MODIFIED_PREFIX: &str = "//! Modified:";
const HIPPARCHUS_MARKER: &str = "//! Hipparchus:";
const UPSTREAM_ROOT: &str = "src/main/java/org/orekit/";
const FENCE: &str = "```";
/// The attribution test a port crate must have.
pub const PORT_CRATE_TEST: &str = "tests/ork002_attribution.rs";

/// NOTICE section required from the first PR that merges Orekit-derived code (ADR-0021 §8).
pub const NOTICE_OREKIT_SECTION: &str = "Third-party code: Orekit 14.0";
/// NOTICE section required from the first PR that merges a file derived from a Hipparchus-based
/// Orekit file (ADR-0021 §8).
pub const NOTICE_HIPPARCHUS_SECTION: &str =
    "Third-party code: Hipparchus 5.0 notices carried through Orekit 14.0";
const NOTICE_SECTION_PREFIX: &str = "Third-party code:";
/// Text the Orekit section must contain: the tag, the commit and the holder of Orekit's NOTICE.
/// "2002-2026 CS GROUP" is the holder of Orekit's NOTICE as ADR-0021 §8 quotes it.
const NOTICE_OREKIT_NEEDS: [&str; 3] = ["14.0", "884e7fd", "2002-2026 CS GROUP"];
/// Text the Hipparchus section must contain: the tag, the commit and the three pertinent notices.
const NOTICE_HIPPARCHUS_NEEDS: [&str; 7] = [
    "5.0",
    "3d74532",
    // ADR-0021 §8 quotes this notice verbatim; the other two it paraphrases (holder and years).
    "Hipparchus, Copyright 2016-2021 The Hipparchus project",
    "The Apache Software Foundation",
    "2001-2016",
    "CS GROUP",
    "2010-2012",
];
/// The Hipparchus notice that does not pertain to these files (ADR-0021 §8).
const NOTICE_HIPPARCHUS_EXCLUDED: &str = "Ulf Adams";

/// Orekit 14.0 files (relative to Orekit's Java source root) that state, file by file, that they
/// are based on Hipparchus code (ADR-0021 §8, the eleven file-level statements).
const HIPPARCHUS_FILES: [&str; 11] = [
    "propagation/events/EventState.java",
    "propagation/events/FieldEventState.java",
    "propagation/events/EventSlopeFilter.java",
    "propagation/events/FieldEventSlopeFilter.java",
    "propagation/events/FilterType.java",
    "propagation/events/Transformer.java",
    "propagation/sampling/OrekitStepNormalizer.java",
    "propagation/sampling/FieldOrekitStepNormalizer.java",
    "models/earth/tessellation/InsidePointFinder.java",
    "models/earth/tessellation/EllipsoidTessellator.java",
    "propagation/semianalytical/dsst/utilities/NewcombOperators.java",
];

/// The eight Orekit files whose header is the Apache Software Foundation one (ADR-0021 §8).
const ASF_HEADER_FILES: [&str; 8] = [
    "propagation/events/EventState.java",
    "propagation/events/FieldEventState.java",
    "propagation/events/EventSlopeFilter.java",
    "propagation/events/FieldEventSlopeFilter.java",
    "propagation/events/FilterType.java",
    "propagation/events/Transformer.java",
    "propagation/sampling/OrekitStepNormalizer.java",
    "propagation/sampling/FieldOrekitStepNormalizer.java",
];
const OCEAN_LOADING: &str = "models/earth/displacement/OceanLoading.java";
const LAAS2015: &str = "ssa/collision/shorttermencounter/probability/twod/Laas2015.java";

/// The provenance a derived file states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedFile {
    /// Upstream path relative to Orekit's Java source root, ending in `.java`.
    pub upstream: String,
    /// The SPDX licence expression.
    pub licence: String,
}

/// What [`check_crate`] (or [`check_workspace_notice`], summed) found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrateReport {
    /// Number of derived files.
    pub derived: usize,
    /// Number of derived files based on Hipparchus code ([`is_hipparchus_based`]).
    pub hipparchus_based: usize,
    /// Names (directory names) of the crates holding derived files.
    pub crates: Vec<String>,
    /// Paths, relative to the workspace root, of the Hipparchus-based derived files.
    pub hipparchus_files: Vec<String>,
    /// Number of `.rs` files scanned.
    pub scanned: usize,
    /// Names of the crates classified as port crates ([`is_port_crate`]).
    pub port_crates: Vec<String>,
}

/// Whether an upstream path (relative to Orekit's Java source root) is based on Hipparchus code
/// under ADR-0021 §8: one of the eleven files, or an `OrekitXxx`/`FieldOrekitXxx` file directly in
/// `propagation/sampling` (that package's statement).
#[must_use]
pub fn is_hipparchus_based(upstream: &str) -> bool {
    HIPPARCHUS_FILES.contains(&upstream)
        || upstream
            .strip_prefix("propagation/sampling/")
            .is_some_and(|f| {
                !f.contains('/') && (f.starts_with("Orekit") || f.starts_with("FieldOrekit"))
            })
}

/// Whether a file directly in `propagation/events` (not a subpackage), neither listed nor a
/// detector, must state on a `//! Hipparchus:` line whether it belongs to the package's low-level
/// layer, which `propagation/events/package-info.java` says is based on Hipparchus. Its members
/// cannot be listed without reading Orekit, so the port that touches them classifies each one.
#[must_use]
pub fn needs_hipparchus_classification(upstream: &str) -> bool {
    !is_hipparchus_based(upstream)
        && upstream
            .strip_prefix("propagation/events/")
            .is_some_and(|f| !f.contains('/') && !f.ends_with("Detector.java"))
}

/// Whether `lower` (lower-cased) contains `word` not preceded by a letter, so that "port of"
/// does not match "support of" and "ported" does not match "supported".
fn has_word(lower: &str, word: &str) -> bool {
    lower.match_indices(word).any(|(i, _)| {
        lower
            .get(..i)
            .and_then(|b| b.chars().last())
            .is_none_or(|c| !c.is_alphabetic())
    })
}

/// Porting phrases that, on a comment together with the upstream project's name, mark a file as derived.
const PORTING_PHRASES: [&str; 8] = [
    "port of",
    "ported",
    "translation of",
    "translated",
    "derived from",
    "adapted from",
    "copied from",
    "transcribed",
];

/// The text of every comment in a Rust source, outside string and character literals: line
/// comments (leading or trailing code), doc comments, and each line of a block comment (nested
/// block comments included). Raw strings (`r"…"`, `r#"…"#`, `br"…"`), byte strings and escapes
/// are skipped; a `'` starts a character literal only when one closes it, otherwise a lifetime.
fn comment_texts(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(ch) = at(i) {
        match (ch, at(i + 1)) {
            ('/', Some('/')) => {
                let mut s = String::new();
                i += 2;
                while let Some(x) = at(i).filter(|&x| x != '\n') {
                    s.push(x);
                    i += 1;
                }
                out.push(s);
            }
            ('/', Some('*')) => {
                let mut depth = 1usize;
                let mut s = String::new();
                i += 2;
                while depth > 0 {
                    match (at(i), at(i + 1)) {
                        (None, _) => break,
                        (Some('*'), Some('/')) => {
                            depth -= 1;
                            i += 2;
                        }
                        (Some('/'), Some('*')) => {
                            depth += 1;
                            i += 2;
                        }
                        (Some('\n'), _) => {
                            out.push(std::mem::take(&mut s));
                            i += 1;
                        }
                        (Some(x), _) => {
                            s.push(x);
                            i += 1;
                        }
                    }
                }
                out.push(s);
            }
            ('"', _) => {
                i += 1;
                while let Some(x) = at(i) {
                    i += if x == '\\' { 2 } else { 1 };
                    if x == '"' {
                        break;
                    }
                }
            }
            ('r', Some('#' | '"'))
                if i == 0
                    || at(i - 1)
                        .is_some_and(|p| p == 'b' || !(p.is_alphanumeric() || p == '_')) =>
            {
                let mut j = i + 1;
                let mut hashes = 0;
                while at(j) == Some('#') {
                    hashes += 1;
                    j += 1;
                }
                if at(j) == Some('"') {
                    i = j + 1;
                    'raw: while let Some(x) = at(i) {
                        i += 1;
                        if x == '"' && (0..hashes).all(|k| at(i + k) == Some('#')) {
                            i += hashes;
                            break 'raw;
                        }
                    }
                } else {
                    i += 1; // a raw identifier such as r#type
                }
            }
            ('\'', Some('\\')) => {
                i += 3;
                while at(i).is_some_and(|x| x != '\'') {
                    i += 1;
                }
                i += 1;
            }
            ('\'', Some(_)) if at(i + 2) == Some('\'') => i += 3,
            _ => i += 1,
        }
    }
    out
}

/// Whether a comment's text signals upstream-derived code (see the module docs).
fn derived_signal(comment: &str, in_port_crate: bool) -> bool {
    let lower = comment.to_lowercase();
    if lower.contains("org/orekit") || lower.contains("org.orekit") {
        return true;
    }
    if lower.contains("orekit") && PORTING_PHRASES.iter().any(|p| has_word(&lower, p)) {
        return true;
    }
    let t = comment.trim_start_matches(['!', '/', '*', ' ']);
    in_port_crate
        && t.strip_prefix("SPDX-FileCopyrightText:")
            .is_some_and(|h| !h.trim_end().ends_with(INSTITUTE))
}

/// Lines of `lines` with every doc line inside a fenced block (and the fence lines) blanked, and
/// whether a fence is left open. Header lines inside a fence do not count.
fn unfenced<'a>(lines: &[&'a str]) -> (Vec<&'a str>, bool) {
    let mut in_fence = false;
    let mut out = Vec::with_capacity(lines.len());
    for &l in lines {
        let fence = l
            .trim_start()
            .strip_prefix("//!")
            .is_some_and(|d| d.trim_start().starts_with(FENCE));
        if fence {
            in_fence = !in_fence;
            out.push("");
        } else {
            out.push(if in_fence { "" } else { l });
        }
    }
    (out, in_fence)
}

/// More than one licence, institute or Modified line anywhere in the file.
fn duplicate_problems(lines: &[&str], problems: &mut Vec<String>) {
    let count = |pred: &dyn Fn(&str) -> bool| lines.iter().filter(|l| pred(l.trim_start())).count();
    for (n, what) in [
        (
            count(&|l| l.starts_with(LICENCE_PREFIX)),
            "SPDX-License-Identifier",
        ),
        (
            count(&|l| l.starts_with(COPYRIGHT_PREFIX) && l.ends_with(INSTITUTE)),
            "institute SPDX-FileCopyrightText",
        ),
        (
            count(&|l| l.starts_with(MODIFIED_PREFIX)),
            "`//! Modified:`",
        ),
    ] {
        if n > 1 {
            problems.push(format!("{n} {what} lines; a derived file has exactly one"));
        }
    }
}

/// Index of the first line after the leading comment block (comments, blank lines and `#![...]`
/// inner attributes).
fn header_block_end(lines: &[&str]) -> usize {
    lines
        .iter()
        .position(|l| {
            let t = l.trim();
            !(t.is_empty() || t.starts_with("//") || t.starts_with("#!["))
        })
        .unwrap_or(lines.len())
}

/// `YYYY` or `YYYY-YYYY` followed by a space and the institute's name.
fn is_dated_institute(text: &str) -> bool {
    let Some(years) = text
        .strip_suffix(INSTITUTE)
        .and_then(|y| y.strip_suffix(' '))
    else {
        return false;
    };
    let year = |y: &str| y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit());
    match years.split_once('-') {
        Some((a, b)) => year(a) && year(b),
        None => year(years),
    }
}

fn valid_upstream(p: &str) -> bool {
    p.len() > ".java".len()
        && !p.starts_with('/')
        && !p.contains("//")
        && !p.contains("..")
        && p.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._$-".contains(&b))
}

fn valid_licence(e: &str) -> bool {
    match e.strip_prefix("Apache-2.0") {
        Some("") => true,
        Some(rest) => rest.strip_prefix(" AND ").is_some_and(|id| {
            id == "MIT"
                || id.strip_prefix("LicenseRef-").is_some_and(|n| {
                    !n.is_empty()
                        && n.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"-.".contains(&b))
                })
        }),
        None => false,
    }
}

/// Order: upstream copyrights (the last one), institute, licence, Port line, Modified line.
fn order_problems(at: [Option<usize>; 5], problems: &mut Vec<String>) {
    const WHAT: [&str; 4] = [
        "the upstream copyright lines must come before the institute's",
        "the institute's copyright line must come before the licence line",
        "the licence line must come before the Port of Orekit line",
        "the Port of Orekit line must come before the Modified line",
    ];
    for (pair, what) in at.windows(2).zip(WHAT) {
        if let [Some(a), Some(b)] = pair {
            if a >= b {
                problems.push(what.to_owned());
            }
        }
    }
}

/// `//! Hipparchus:` lines of the (unfenced) header block.
fn hipparchus_markers<'a>(block: &[&'a str]) -> Vec<&'a str> {
    block
        .iter()
        .filter_map(|l| l.strip_prefix(HIPPARCHUS_MARKER))
        .map(str::trim)
        .collect()
}

/// The duties of the files ADR-0021 §8 names.
fn named_file_problems(
    upstream: &str,
    block: &[&str],
    upstream_copyrights: &[&str],
    licence: &str,
    problems: &mut Vec<String>,
) {
    let docs = |needle: &str| {
        block
            .iter()
            .any(|l| l.starts_with("//!") && l.contains(needle))
    };
    if ASF_HEADER_FILES.contains(&upstream)
        && !upstream_copyrights
            .iter()
            .any(|c| c.contains("The Apache Software Foundation"))
    {
        problems.push(format!(
            "{upstream} has the ASF header: an SPDX-FileCopyrightText line must name The Apache \
             Software Foundation (ADR-0021 §8 fallback)"
        ));
    }
    if upstream == OCEAN_LOADING {
        if licence == "Apache-2.0" {
            problems.push(format!(
                "{upstream} needs `Apache-2.0 AND <id>` for the IERS terms"
            ));
        }
        for needle in [
            "Copyright (C) 2008 IERS Conventions Center",
            "not IERS Conventions software",
            "not endorsed by the IERS Conventions Center",
        ] {
            if !docs(needle) {
                problems.push(format!(
                    "{upstream}: the module docs must contain {needle:?}"
                ));
            }
        }
    }
    if upstream == LAAS2015 {
        if !(licence == "Apache-2.0 AND MIT" || licence.starts_with("Apache-2.0 AND LicenseRef-")) {
            problems.push(format!(
                "{upstream} needs `Apache-2.0 AND MIT` (or a LicenseRef) for its MIT block"
            ));
        }
        if !upstream_copyrights
            .iter()
            .any(|c| c.contains("2019 Romain Serra"))
        {
            problems.push(format!(
                "{upstream} needs the SPDX-FileCopyrightText line 2019 Romain Serra"
            ));
        }
    }
    let markers = hipparchus_markers(block);
    if is_hipparchus_based(upstream)
        && !markers
            .iter()
            .any(|m| !m.is_empty() && !m.to_lowercase().starts_with("not"))
    {
        problems.push(format!(
            "{upstream} is based on Hipparchus code (ADR-0021 §8): a `//! Hipparchus:` \
             line must repeat the Orekit file's statement"
        ));
    }
    if needs_hipparchus_classification(upstream) && !markers.iter().any(|m| !m.is_empty()) {
        problems.push(format!(
            "{upstream} is in propagation/events: a `//! Hipparchus:` line must give the \
             Orekit statement or say why the file is not in the low-level layer"
        ));
    }
}

/// The single Port line (in the leading header block) and the upstream path it names.
fn port_line(
    lines: &[&str],
    block_end: usize,
    problems: &mut Vec<String>,
) -> (Option<usize>, Option<String>) {
    let port_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            let t = l.trim_start();
            (t.starts_with("//!") || t.starts_with("/*!")) && has_word(&t.to_lowercase(), "port of")
        })
        .map(|(i, _)| i)
        .collect();
    let port = match port_lines.as_slice() {
        [i] if *i < block_end => Some(*i),
        [_] => {
            problems.push("the Port of Orekit line is not in the leading header block".to_owned());
            None
        }
        [] => {
            problems.push(
                "no `//! Port of Orekit 14.0 `src/main/java/org/orekit/<path>.java`.` line"
                    .to_owned(),
            );
            None
        }
        _ => {
            problems.push(format!(
                "{} Port lines; a derived file has exactly one",
                port_lines.len()
            ));
            None
        }
    };
    let upstream = port
        .and_then(|i| lines.get(i))
        .and_then(|l| l.strip_prefix(PORT_PREFIX))
        .and_then(|rest| rest.strip_suffix(PORT_SUFFIX))
        .map(|p| format!("{p}.java"));
    match (port, &upstream) {
        (Some(_), None) => problems.push(
            "the Port line must read `//! Port of Orekit 14.0 `src/main/java/org/orekit/<path>.java`.`"
                .to_owned(),
        ),
        (Some(_), Some(p)) if !valid_upstream(p) => {
            problems.push(format!("upstream path {p:?} is not a file under {UPSTREAM_ROOT}"));
        }
        _ => {}
    }
    (port, upstream)
}

fn licence_problems(licence_expr: Option<&str>, problems: &mut Vec<String>) {
    match licence_expr {
        None => {
            problems.push("no SPDX-License-Identifier line in the leading header block".to_owned());
        }
        Some(e) if !valid_licence(e) => problems.push(format!(
            "licence expression {e:?} is not `Apache-2.0`, `Apache-2.0 AND MIT` or \
             `Apache-2.0 AND LicenseRef-<name>`"
        )),
        Some(_) => {}
    }
}

fn check_file(text: &str, in_port_crate: bool) -> Result<Option<DerivedFile>, Vec<String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !comment_texts(text)
        .iter()
        .any(|c| derived_signal(c, in_port_crate))
    {
        return Ok(None);
    }
    let raw: Vec<&str> = text.lines().map(str::trim_end).collect();
    let mut problems = Vec::new();
    let (lines, open_fence) = unfenced(&raw);
    if open_fence {
        problems.push("the module docs open a fenced block that is never closed".to_owned());
    }
    duplicate_problems(&lines, &mut problems);
    let block_end = header_block_end(&raw);
    let block = lines.get(..block_end).unwrap_or(&[]);
    let find = |pred: &dyn Fn(&str) -> bool| block.iter().position(|l| pred(l));

    if raw.iter().any(|l| l.trim_start().starts_with("/*")) {
        problems.push(
            "write the header and module docs as `//` and `//!` lines, not `/* */`".to_owned(),
        );
    }
    let institute = find(&|l| l.starts_with(COPYRIGHT_PREFIX) && l.ends_with(INSTITUTE));
    let upstream_at: Vec<usize> = block
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with(COPYRIGHT_PREFIX) && !l.ends_with(INSTITUTE))
        .map(|(i, _)| i)
        .collect();
    let upstream_copyrights: Vec<&str> = upstream_at
        .iter()
        .filter_map(|&i| block.get(i))
        .filter_map(|l| l.strip_prefix(COPYRIGHT_PREFIX))
        .collect();
    let licence = find(&|l| l.starts_with(LICENCE_PREFIX));
    let modified = find(&|l| l.starts_with(MODIFIED_PREFIX));

    if upstream_copyrights.is_empty() {
        problems.push(
            "no upstream SPDX-FileCopyrightText line in the leading header block (the Java \
             header's Copyright lines, or the ADR-0021 §8 fallback)"
                .to_owned(),
        );
    }
    if upstream_copyrights.iter().any(|c| c.trim().is_empty()) {
        problems.push("an upstream SPDX-FileCopyrightText line is empty".to_owned());
    }
    match institute
        .and_then(|i| block.get(i))
        .and_then(|l| l.strip_prefix(COPYRIGHT_PREFIX))
    {
        None => problems.push(format!(
            "no SPDX-FileCopyrightText line for the {INSTITUTE} in the leading header block"
        )),
        Some(t) if !is_dated_institute(t) => {
            problems.push(format!(
                "the institute's line {t:?} must read `YYYY {INSTITUTE}`"
            ));
        }
        Some(_) => {}
    }
    let licence_expr = licence
        .and_then(|i| block.get(i))
        .and_then(|l| l.strip_prefix(LICENCE_PREFIX))
        .map(str::trim);
    licence_problems(licence_expr, &mut problems);

    let (port, upstream) = port_line(&lines, block_end, &mut problems);
    match modified
        .and_then(|i| block.get(i))
        .and_then(|l| l.strip_prefix(MODIFIED_PREFIX))
    {
        None => problems.push("no `//! Modified:` line in the leading header block".to_owned()),
        Some(t) if t.trim().is_empty() => {
            problems.push("the `//! Modified:` line is empty".to_owned());
        }
        Some(_) => {}
    }
    order_problems(
        [
            upstream_at.last().copied(),
            institute,
            licence,
            port,
            modified,
        ],
        &mut problems,
    );
    if let (Some(p), Some(l)) = (&upstream, licence_expr) {
        named_file_problems(p, block, &upstream_copyrights, l, &mut problems);
    }

    match (problems.is_empty(), upstream, licence_expr) {
        (true, Some(upstream), Some(licence)) => Ok(Some(DerivedFile {
            upstream,
            licence: licence.to_owned(),
        })),
        _ => Err(problems),
    }
}

/// Checks the ORK-002 header of one Rust file outside a port crate: `Ok(None)` when nothing in it
/// signals upstream-derived code, `Ok(Some(_))` for a derived file whose header is complete,
/// and `Err` with every problem otherwise.
///
/// # Errors
/// Each missing, malformed or misordered header line and each unmet duty of a named file.
pub fn check_derived_file(text: &str) -> Result<Option<DerivedFile>, Vec<String>> {
    check_file(text, false)
}

/// As [`check_derived_file`], for a file in a port crate, where an upstream
/// `SPDX-FileCopyrightText` line alone also marks the file as derived.
///
/// # Errors
/// As [`check_derived_file`].
pub fn check_port_crate_file(text: &str) -> Result<Option<DerivedFile>, Vec<String>> {
    check_file(text, true)
}

/// Every `.rs` file under `dir`, skipping only `skip` (the crate's own build directory, if any).
fn rust_files(dir: &Path, skip: &Path, out: &mut Vec<PathBuf>, problems: &mut Vec<String>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            problems.push(format!("{}: cannot read directory: {e}", dir.display()));
            return;
        }
    };
    for entry in entries {
        let path = match entry {
            Ok(e) => e.path(),
            Err(e) => {
                problems.push(format!("{}: {e}", dir.display()));
                continue;
            }
        };
        if path.is_dir() {
            if path != skip {
                rust_files(&path, skip, out, problems);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The `LicenseRef-*` identifiers of an SPDX expression.
fn licence_refs(expr: &str) -> impl Iterator<Item = &str> {
    expr.split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .filter(|w| w.starts_with("LicenseRef-"))
}

/// Whether a crate is a port crate: its `PORTING.md` or `PARITY-CONTRACT.md` names Orekit.
#[must_use]
pub fn is_port_crate(crate_dir: &Path) -> bool {
    ["PORTING.md", "PARITY-CONTRACT.md"].iter().any(|f| {
        fs::read_to_string(crate_dir.join(f)).is_ok_and(|t| t.to_lowercase().contains("orekit"))
    })
}

fn rel(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Whether `PORTING.md` maps a Rust file to its upstream file and marks it modified, on one line.
fn porting_maps(porting: &str, rust_rel: &str, upstream: &str) -> bool {
    let java = format!("org/orekit/{upstream}");
    porting.lines().any(|l| {
        l.contains(rust_rel)
            && l.match_indices(&java).any(|(i, _)| {
                let before = l.get(..i).and_then(|b| b.chars().last());
                let after = l.get(i + java.len()..).and_then(|a| a.chars().next());
                before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
                    && after.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '/'))
            })
            && l.to_lowercase().contains("modified")
    })
}

/// Checks every `.rs` file of the crate at `crate_dir` (all directories but `target`), its
/// `PORTING.md`, its attribution test and the `LICENSES/` texts its derived files name, for the
/// workspace at `root`.
///
/// # Errors
/// Every problem found, each prefixed with the file it concerns.
pub fn check_crate(root: &Path, crate_dir: &Path) -> Result<CrateReport, Vec<String>> {
    let mut problems = Vec::new();
    let mut files = Vec::new();
    rust_files(
        crate_dir,
        &crate_dir.join("target"),
        &mut files,
        &mut problems,
    );
    files.sort();
    let port_crate = is_port_crate(crate_dir);
    let name = crate_dir
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut report = CrateReport {
        scanned: files.len(),
        ..CrateReport::default()
    };
    if port_crate {
        report.port_crates.push(name.clone());
    }
    let mut derived = Vec::new();
    for path in &files {
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                problems.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        match check_file(&text, port_crate) {
            Ok(None) => {}
            Ok(Some(d)) => {
                report.derived += 1;
                if is_hipparchus_based(&d.upstream) {
                    report.hipparchus_based += 1;
                    report.hipparchus_files.push(rel(path, root));
                }
                for r in licence_refs(&d.licence) {
                    if !root.join("LICENSES").join(format!("{r}.txt")).is_file() {
                        problems.push(format!("{}: LICENSES/{r}.txt is missing", path.display()));
                    }
                }
                derived.push((path.clone(), d.upstream));
            }
            Err(ps) => problems.extend(ps.into_iter().map(|p| format!("{}: {p}", path.display()))),
        }
    }
    if !derived.is_empty() {
        report.crates.push(name.clone());
        if !port_crate {
            problems.push(format!(
                "{name}: holds code derived from Orekit, but neither PORTING.md nor \
                 PARITY-CONTRACT.md names Orekit (Orekit code goes in port crates only)"
            ));
        }
        match fs::read_to_string(crate_dir.join("PORTING.md")) {
            Ok(porting) => {
                for (path, up) in &derived {
                    if !porting_maps(&porting, &rel(path, crate_dir), up) {
                        problems.push(format!(
                            "{}: PORTING.md has no line naming {}, org/orekit/{up} and \
                             \"modified\"",
                            path.display(),
                            rel(path, crate_dir)
                        ));
                    }
                }
            }
            Err(e) => problems.push(format!("{}: {e}", crate_dir.join("PORTING.md").display())),
        }
    }
    if port_crate {
        if report.derived == 0 {
            problems.push(format!(
                "{name}: a port crate (its PORTING.md or PARITY-CONTRACT.md names Orekit) has no \
                 file with the ORK-002 header"
            ));
        }
        if !crate_dir.join(PORT_CRATE_TEST).is_file() {
            problems.push(format!("{name}: a port crate needs {PORT_CRATE_TEST}"));
        }
    }
    if problems.is_empty() {
        Ok(report)
    } else {
        Err(problems)
    }
}

/// The text of a NOTICE section: from its heading to the next `Third-party code:` heading.
fn section<'a>(notice: &'a str, heading: &str) -> Option<&'a str> {
    let start = notice.find(heading)?;
    let body = notice.get(start + heading.len()..)?;
    let end = body.find(NOTICE_SECTION_PREFIX).unwrap_or(body.len());
    body.get(..end)
}

/// Checks the NOTICE sections against the derived code present (ADR-0021 §8, "NOTICE"): each
/// section exists exactly when due ("in the first PR that merges upstream-derived code, not
/// before"), and a section that is due names what §8 requires.
///
/// # Errors
/// A message for each section that is missing, present too early or incomplete.
pub fn check_notice(notice: &str, report: &CrateReport) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    let checks: [(&str, bool, &[&str], &[String]); 2] = [
        (
            NOTICE_OREKIT_SECTION,
            report.derived > 0,
            &NOTICE_OREKIT_NEEDS,
            &report.crates,
        ),
        (
            NOTICE_HIPPARCHUS_SECTION,
            report.hipparchus_based > 0,
            &NOTICE_HIPPARCHUS_NEEDS,
            &report.hipparchus_files,
        ),
    ];
    for (heading, due, needs, listed) in checks {
        match (section(notice, heading), due) {
            (None, true) => problems.push(format!("NOTICE lacks the section {heading:?}")),
            (Some(_), false) => problems.push(format!(
                "NOTICE has the section {heading:?} but no derived file needs it yet"
            )),
            (Some(body), true) => {
                for n in needs
                    .iter()
                    .copied()
                    .chain(listed.iter().map(String::as_str))
                {
                    if !body.contains(n) {
                        problems.push(format!("NOTICE section {heading:?} does not contain {n:?}"));
                    }
                }
            }
            (None, false) => {}
        }
    }
    if section(notice, NOTICE_HIPPARCHUS_SECTION)
        .is_some_and(|b| b.contains(NOTICE_HIPPARCHUS_EXCLUDED))
    {
        problems.push(format!(
            "NOTICE section {NOTICE_HIPPARCHUS_SECTION:?} must not carry the {NOTICE_HIPPARCHUS_EXCLUDED} \
             notice (it does not pertain, ADR-0021 §8)"
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// Runs [`check_crate`] on every crate under `root/crates` and [`check_notice`] on `root/NOTICE`
/// with the summed report.
///
/// # Errors
/// Every problem found in any crate or in NOTICE.
pub fn check_workspace_notice(root: &Path) -> Result<CrateReport, Vec<String>> {
    let mut problems = Vec::new();
    let mut total = CrateReport::default();
    let mut crates: Vec<PathBuf> = match fs::read_dir(root.join("crates")) {
        Ok(e) => e
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect(),
        Err(e) => return Err(vec![format!("{}: {e}", root.join("crates").display())]),
    };
    crates.sort();
    for krate in &crates {
        match check_crate(root, krate) {
            Ok(r) => {
                total.derived += r.derived;
                total.hipparchus_based += r.hipparchus_based;
                total.crates.extend(r.crates);
                total.hipparchus_files.extend(r.hipparchus_files);
                total.scanned += r.scanned;
                total.port_crates.extend(r.port_crates);
            }
            Err(ps) => problems.extend(ps),
        }
    }
    match fs::read_to_string(root.join("NOTICE")) {
        Ok(notice) => {
            if let Err(ps) = check_notice(&notice, &total) {
                problems.extend(ps);
            }
        }
        Err(e) => problems.push(format!("NOTICE: {e}")),
    }
    if problems.is_empty() {
        Ok(total)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // REUSE-IgnoreStart (fixture headers, not this file's copyright or licence)
    const CP: &str = "// SPDX-FileCopyrightText: 2002-2025 CS GROUP";
    const ASF: &str = "// SPDX-FileCopyrightText: The Apache Software Foundation";
    const INST: &str = "// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute";
    const LIC: &str = "// SPDX-License-Identifier: Apache-2.0";
    const PORT: &str = "//! Port of Orekit 14.0 `src/main/java/org/orekit/time/TimeOffset.java`.";
    const MODIFIED: &str =
        "//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.";
    // REUSE-IgnoreEnd

    fn file(lines: &[&str]) -> String {
        let mut out = String::new();
        for l in lines {
            out.push_str(l);
            out.push('\n');
        }
        out
    }

    fn good() -> String {
        file(&[CP, INST, LIC, PORT, MODIFIED, "", "pub struct TimeOffset;"])
    }

    fn port_of(upstream: &str, extra: &[&str]) -> String {
        let port = format!("//! Port of Orekit 14.0 `src/main/java/org/orekit/{upstream}`.");
        let mut lines = vec![CP, INST, LIC, port.as_str(), MODIFIED];
        lines.extend_from_slice(extra);
        lines.push("pub struct T;");
        file(&lines)
    }

    fn fails_with(text: &str, needle: &str) {
        match check_derived_file(text) {
            Err(ps) => assert!(
                ps.iter().any(|p| p.contains(needle)),
                "expected a problem containing {needle:?}, got {ps:?}"
            ),
            Ok(r) => panic!("expected a failure containing {needle:?}, got {r:?}"),
        }
    }

    fn passes(text: &str) {
        let r = check_derived_file(text);
        assert!(r.as_ref().is_ok_and(Option::is_some), "{r:?}");
    }

    /// Verifies: ORK-002
    #[test]
    fn a_complete_header_passes_and_names_its_source() {
        let d = check_derived_file(&good())
            .expect("complete header")
            .expect("derived");
        assert_eq!(d.upstream, "time/TimeOffset.java");
        assert_eq!(d.licence, "Apache-2.0");
        // A byte-order mark does not hide the header.
        passes(&format!("\u{feff}{}", good()));
    }

    /// Verifies: ORK-002
    #[test]
    fn the_published_templates_are_consistent() {
        let header = HEADER_TEMPLATE
            .replace(
                "<each Copyright line of the Java header, verbatim>",
                "2002-2025 CS GROUP",
            )
            .replace("<path>", "time/TimeOffset");
        passes(&format!("{header}\npub struct T;\n"));
        assert!(PORT_CRATE_TEST_TEMPLATE.contains("check_crate"));
        assert!(PORT_CRATE_TEST_TEMPLATE.contains("check_workspace_notice"));
        assert!(PORTING_ROW_TEMPLATE.contains("modified"));
    }

    /// Verifies: ORK-002
    #[test]
    fn a_file_of_our_own_is_not_derived() {
        let own = file(&[
            INST,
            LIC,
            "//! FerroAstro's own module; Orekit is an oracle for it.",
        ]);
        assert_eq!(check_derived_file(&own), Ok(None));
        // "support of" and "supported" are not porting phrases.
        let words = file(&[
            INST,
            LIC,
            "//! Support of Orekit 14.0 formats, as supported by Orekit.",
        ]);
        assert_eq!(check_derived_file(&words), Ok(None));
        // An upstream holder alone marks a file as derived only inside a port crate (ERFA ports
        // elsewhere carry their own holders).
        let erfa = file(&[
            "// SPDX-FileCopyrightText: 2013-2023 NumFOCUS Foundation",
            INST,
            LIC,
        ]);
        assert_eq!(check_derived_file(&erfa), Ok(None));
        assert!(check_port_crate_file(&erfa).is_err());
    }

    /// Verifies: ORK-002
    #[test]
    fn each_missing_header_line_fails() {
        fails_with(&file(&[INST, LIC, PORT, MODIFIED]), "no upstream");
        fails_with(&file(&[CP, LIC, PORT, MODIFIED]), "for the Proper-Time");
        fails_with(
            &file(&[CP, INST, PORT, MODIFIED]),
            "no SPDX-License-Identifier",
        );
        fails_with(&file(&[CP, INST, LIC, PORT]), "no `//! Modified:` line");
        fails_with(
            &file(&[
                CP,
                INST,
                LIC,
                "//! From src/main/java/org/orekit/time/TimeOffset.java.",
                MODIFIED,
            ]),
            "no `//! Port of Orekit 14.0",
        );
    }

    /// Verifies: ORK-002
    #[test]
    fn other_spellings_of_the_port_line_are_derived_and_fail() {
        // Refuting-check reproducers (finding 1): a paraphrased Port line and a block-comment header.
        fails_with(
            &file(&[
                INST,
                LIC,
                "//! Port of the Orekit 14.0 class TimeOffset.",
                "pub struct T;",
            ]),
            "the Port line must read",
        );
        fails_with(
            &file(&[
                INST,
                LIC,
                "/*! Port of Orekit 14.0 `src/main/java/org/orekit/time/TimeOffset.java`. */",
                "pub struct T;",
            ]),
            "not `/* */`",
        );
        // An upstream holder in a port crate, with no Port line at all.
        let r = check_port_crate_file(&file(&[
            CP,
            INST,
            LIC,
            "//! Keplerian orbit.",
            "pub struct T;",
        ]));
        assert!(r.is_err_and(|ps| ps.iter().any(|p| p.contains("no `//! Port of"))));
    }

    /// Verifies: ORK-002
    #[test]
    fn a_fence_exempts_nothing() {
        // Refuting-check reproducers (finding 2).
        fails_with(
            &file(&[CP, "//! ```text", PORT, MODIFIED]),
            "for the Proper-Time",
        );
        fails_with(
            &file(&["//! ```rust", "//! ", PORT, MODIFIED, "pub struct T;"]),
            "no upstream",
        );
    }

    /// Verifies: ORK-002
    #[test]
    fn misordered_scattered_or_malformed_lines_fail() {
        fails_with(
            &file(&[INST, CP, LIC, PORT, MODIFIED]),
            "upstream copyright lines must come before",
        );
        fails_with(
            &good().replace("Apache-2.0\n", "MIT\n"),
            "is not `Apache-2.0`",
        );
        fails_with(
            &good().replace("Apache-2.0\n", "Apache-2.0 AND GPL-3.0-only\n"),
            "is not `Apache-2.0`",
        );
        fails_with(
            &good().replace("TimeOffset.java`.", "TimeOffset`."),
            "the Port line must read",
        );
        fails_with(
            &good().replace("time/TimeOffset.java", "../x.java"),
            "is not a file under",
        );
        fails_with(
            &good().replace("time/TimeOffset.java", "/etc/x.java"),
            "is not a file under",
        );
        fails_with(
            &good().replace("time/TimeOffset.java", " /x y.java"),
            "is not a file under",
        );
        // Finding 7: lines spread between code, an empty Modified line, an undated institute line.
        fails_with(
            &file(&[
                "pub struct A;",
                CP,
                "fn f() {}",
                INST,
                "const X: u8 = 0;",
                LIC,
                PORT,
                MODIFIED,
            ]),
            "leading header block",
        );
        fails_with(&file(&[CP, INST, LIC, PORT, "//! Modified:"]), "is empty");
        fails_with(
            &file(&[
                CP,
                "// SPDX-FileCopyrightText: Proper-Time Physics Institute",
                LIC,
                PORT,
                MODIFIED,
            ]),
            "must read `YYYY",
        );
        // Notes: two Port lines.
        fails_with(
            &file(&[CP, INST, LIC, PORT, PORT, MODIFIED]),
            "2 Port lines",
        );
    }

    /// Verifies: ORK-002
    #[test]
    fn hipparchus_based_files_repeat_the_statement_on_a_marker_line() {
        let ev = "propagation/events/EventState.java";
        fails_with(&port_of(ev, &[]), "must repeat the Orekit file's statement");
        // Finding 6: a mention inside a fence, or a denial, is not the statement.
        fails_with(
            &port_of(
                ev,
                &["//! ```text", "//! Hipparchus: heavily based", "//! ```"],
            ),
            "must repeat",
        );
        fails_with(
            &port_of(ev, &["//! Not based on Hipparchus."]),
            "must repeat",
        );
        fails_with(
            &port_of(ev, &["//! Hipparchus: not based on it."]),
            "must repeat",
        );
        fails_with(&port_of(ev, &["//! ```text"]), "never closed");
        let asf = port_of(
            ev,
            &["//! Hipparchus: heavily based on Hipparchus's EventState."],
        )
        .replacen(CP, &format!("{CP}\n{ASF}"), 1);
        passes(&asf);
        assert!(is_hipparchus_based(
            "propagation/sampling/OrekitFixedStepHandler.java"
        ));
        assert!(is_hipparchus_based(
            "models/earth/tessellation/InsidePointFinder.java"
        ));
        assert!(!is_hipparchus_based("time/TimeOffset.java"));
    }

    /// Verifies: ORK-002
    #[test]
    fn only_the_low_level_layer_needs_the_statement() {
        // Finding 3: subpackages and detectors are not based on Hipparchus.
        passes(&port_of(
            "propagation/events/handlers/StopOnEvent.java",
            &[],
        ));
        passes(&port_of("propagation/events/DateDetector.java", &[]));
        assert!(!is_hipparchus_based(
            "propagation/sampling/StepHandlerMultiplexer.java"
        ));
        passes(&port_of(
            "propagation/sampling/StepHandlerMultiplexer.java",
            &[],
        ));
        // Other files directly in propagation/events are classified explicitly.
        let other = "propagation/events/EventsLogger.java";
        fails_with(
            &port_of(other, &[]),
            "say why the file is not in the low-level layer",
        );
        passes(&port_of(
            other,
            &["//! Hipparchus: not in the low-level layer (a logging utility)."],
        ));
    }

    /// Verifies: ORK-002
    #[test]
    fn named_files_carry_their_extra_duties() {
        // Finding 5.
        let ev = "propagation/events/EventState.java";
        fails_with(
            &port_of(
                ev,
                &["//! Hipparchus: heavily based on Hipparchus's EventState."],
            ),
            "must name The Apache",
        );
        let ocean = port_of(OCEAN_LOADING, &[]);
        fails_with(&ocean, "needs `Apache-2.0 AND <id>`");
        fails_with(&ocean, "not IERS Conventions software");
        let ocean_ok = port_of(
            OCEAN_LOADING,
            &[
                "//! IERS notice: Copyright (C) 2008 IERS Conventions Center ...",
                "//! This module is not IERS Conventions software and is not endorsed by the IERS Conventions Center.",
            ],
        )
        .replace("Apache-2.0\n", "Apache-2.0 AND LicenseRef-IERS-Conventions-Software\n");
        passes(&ocean_ok);
        let laas = port_of(LAAS2015, &[]);
        fails_with(&laas, "needs `Apache-2.0 AND MIT`");
        fails_with(&laas, "2019 Romain Serra");
        let laas_ok = laas
            .replace("Apache-2.0\n", "Apache-2.0 AND MIT\n")
            .replacen(
                CP,
                &format!("{CP}\n// SPDX-FileCopyrightText: 2019 Romain Serra"),
                1,
            );
        passes(&laas_ok);
    }

    /// Verifies: ORK-002
    #[test]
    fn notice_sections_appear_exactly_when_due_and_complete() {
        let none = CrateReport::default();
        let one = CrateReport {
            derived: 1,
            crates: vec!["ferroastro-refsys".to_owned()],
            ..CrateReport::default()
        };
        let hip = CrateReport {
            derived: 1,
            hipparchus_based: 1,
            crates: vec!["ferroastro-propagation".to_owned()],
            hipparchus_files: vec!["crates/ferroastro-propagation/src/events/state.rs".to_owned()],
            ..CrateReport::default()
        };
        let orekit = |krate: &str| {
            format!(
                "{NOTICE_OREKIT_SECTION}\nOrekit 14.0, commit 884e7fd, 2002-2026 CS GROUP.\nDerived crates: {krate}\n"
            )
        };
        assert!(check_notice("", &none).is_ok());
        assert!(check_notice(&orekit("ferroastro-refsys"), &none).is_err());
        assert!(check_notice("", &one).is_err());
        // Finding 4: the heading alone is not enough.
        assert!(check_notice(NOTICE_OREKIT_SECTION, &one).is_err());
        assert!(check_notice(&orekit("ferroastro-other"), &one).is_err());
        assert!(check_notice(&orekit("ferroastro-refsys"), &one).is_ok());
        let hipparchus = format!(
            "{NOTICE_HIPPARCHUS_SECTION}\nHipparchus 5.0, commit 3d74532.\n\
             Hipparchus, Copyright 2016-2021 The Hipparchus project\n\
             The Apache Software Foundation, Copyright 2001-2016\n\
             CS GROUP, Copyright 2010-2012\n\
             Files: crates/ferroastro-propagation/src/events/state.rs\n"
        );
        let both = format!("{}{hipparchus}", orekit("ferroastro-propagation"));
        assert!(check_notice(&both, &hip).is_ok());
        assert!(check_notice(&orekit("ferroastro-propagation"), &hip).is_err());
        let one_prop = CrateReport {
            crates: vec!["ferroastro-propagation".to_owned()],
            ..one
        };
        assert!(check_notice(&both, &one_prop).is_err());
        let ulf = format!("{both}Ulf Adams, Copyright 2018\n");
        assert!(
            check_notice(&ulf, &hip).is_err_and(|ps| ps.iter().any(|p| p.contains("Ulf Adams")))
        );
        let no_files = both.replace(
            "Files: crates/ferroastro-propagation/src/events/state.rs\n",
            "",
        );
        assert!(check_notice(&no_files, &hip).is_err());
    }

    fn scratch(name: &str) -> PathBuf {
        let base = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
            PathBuf::from,
        );
        let dir = base.join("ork002-fixtures").join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("crates/port/src/time")).expect("scratch dir");
        fs::create_dir_all(dir.join("crates/port/tests")).expect("scratch dir");
        fs::create_dir_all(dir.join("LICENSES")).expect("scratch dir");
        dir
    }

    const ROW: &str = "| `src/time/offset.rs` | `org/orekit/time/TimeOffset.java` | modified |\n";

    /// Verifies: ORK-002
    #[test]
    fn a_port_crate_needs_derived_files_porting_md_and_its_test() {
        let root = scratch("crate");
        let krate = root.join("crates/port");
        let own = file(&[
            INST,
            LIC,
            "//! Keplerian orbit, translated from the Java KeplerianOrbit class.",
        ]);
        fs::write(krate.join("src/lib.rs"), &own).expect("write");
        // Not a port crate yet: nothing to check.
        assert_eq!(
            check_crate(&root, &krate).map(|r| (r.derived, r.scanned, r.port_crates)),
            Ok((0, 1, vec![]))
        );
        // Finding 1: once PORTING.md names the upstream project, an empty or untested port crate fails.
        fs::write(krate.join("PORTING.md"), "Ported from Orekit 14.0.\n").expect("write");
        let e = check_crate(&root, &krate).expect_err("no derived file");
        assert!(
            e.iter()
                .any(|p| p.contains("has no file with the ORK-002 header")),
            "{e:?}"
        );
        assert!(e.iter().any(|p| p.contains(PORT_CRATE_TEST)), "{e:?}");
        fs::write(krate.join(PORT_CRATE_TEST), PORT_CRATE_TEST_TEMPLATE).expect("write");
        fs::write(krate.join("src/time/offset.rs"), good()).expect("write");
        let e = check_crate(&root, &krate).expect_err("unmapped");
        assert!(
            e.iter()
                .any(|p| p.contains("PORTING.md has no line naming")),
            "{e:?}"
        );
        // Finding 8: the row must name the Rust file and say "modified", and a longer path that
        // ends in the upstream path does not count.
        for bad in [
            "| `src/time/offset.rs` | `org/orekit/time/TimeOffset.java` |\n",
            "| `src/time/other.rs` | `org/orekit/time/TimeOffset.java` | modified |\n",
            "| `src/time/offset.rs` | `org/orekit/datetime/TimeOffset.java` | modified |\n",
            "| `src/time/offset.rs` | `org/orekit/time/TimeOffset.javax` | modified |\n",
        ] {
            fs::write(krate.join("PORTING.md"), format!("Orekit 14.0\n{bad}")).expect("write");
            assert!(check_crate(&root, &krate).is_err(), "{bad}");
        }
        fs::write(krate.join("PORTING.md"), format!("Orekit 14.0\n{ROW}")).expect("write");
        let ok = check_crate(&root, &krate).expect("complete port crate");
        assert_eq!(
            (ok.derived, ok.crates.clone()),
            (1, vec!["port".to_owned()])
        );
        // Derived code outside src/ is checked too.
        fs::write(
            krate.join("tests/copied.rs"),
            file(&[INST, LIC, PORT, MODIFIED]),
        )
        .expect("write");
        assert!(check_crate(&root, &krate).is_err());
        fs::remove_file(krate.join("tests/copied.rs")).expect("remove");
        // A LicenseRef needs its text.
        let mit = good().replace("Apache-2.0\n", "Apache-2.0 AND LicenseRef-Laas2015\n");
        fs::write(krate.join("src/time/offset.rs"), mit).expect("write");
        let e = check_crate(&root, &krate).expect_err("missing licence text");
        assert!(
            e.iter()
                .any(|p| p.contains("LICENSES/LicenseRef-Laas2015.txt")),
            "{e:?}"
        );
        fs::write(root.join("LICENSES/LicenseRef-Laas2015.txt"), "text").expect("write");
        assert!(check_crate(&root, &krate).is_ok());
        let _ = fs::remove_dir_all(&root);
    }

    /// Verifies: ORK-002
    #[test]
    fn derived_code_outside_a_port_crate_fails() {
        let root = scratch("ladder");
        let krate = root.join("crates/port");
        fs::write(krate.join("src/time/offset.rs"), good()).expect("write");
        let e = check_crate(&root, &krate).expect_err("not a port crate");
        assert!(e.iter().any(|p| p.contains("port crates only")), "{e:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// Verifies: ORK-002
    #[test]
    fn the_workspace_check_sums_crates_and_reads_notice() {
        let root = scratch("workspace");
        let krate = root.join("crates/port");
        fs::write(
            krate.join("src/lib.rs"),
            file(&[INST, LIC, "//! Own code."]),
        )
        .expect("write");
        fs::write(root.join("NOTICE"), "FerroAstro\n").expect("write");
        assert_eq!(
            check_workspace_notice(&root).map(|r| (r.derived, r.scanned)),
            Ok((0, 1))
        );
        fs::write(krate.join("src/time/offset.rs"), good()).expect("write");
        fs::write(krate.join("PORTING.md"), format!("Orekit 14.0\n{ROW}")).expect("write");
        fs::write(krate.join(PORT_CRATE_TEST), PORT_CRATE_TEST_TEMPLATE).expect("write");
        let e = check_workspace_notice(&root).expect_err("NOTICE section missing");
        assert!(e.iter().any(|p| p.contains(NOTICE_OREKIT_SECTION)), "{e:?}");
        fs::write(
            root.join("NOTICE"),
            format!(
                "FerroAstro\n{NOTICE_OREKIT_SECTION}\nOrekit 14.0 884e7fd 2002-2026 CS GROUP; crates: port\n"
            ),
        )
        .expect("write");
        assert!(check_workspace_notice(&root).is_ok());
        let _ = fs::remove_dir_all(&root);
    }

    /// Verifies: ORK-002
    #[test]
    fn every_comment_is_scanned_but_no_string_is() {
        // w6:p1 R2: a trailing comment and a block-comment interior line are signals.
        let trailing = "pub fn f() {} // src/main/java/org/orekit/time/X.java\n";
        fails_with(trailing, "no upstream");
        let block = "/*\n src/main/java/org/orekit/time/X.java\n*/\nfn f() {}\n";
        fails_with(block, "no upstream");
        let nested = "/* outer /* inner */ still org.orekit.time.X */\nfn f() {}\n";
        fails_with(nested, "no upstream");
        // Wider porting phrases, on any comment.
        for line in [
            "// Translation of org.orekit.time.TimeOffset.",
            "// Derived from Orekit's TimeOffset.",
            "// Port of Orekit 14.0 TimeOffset.",
            "/// Adapted from OREKIT.",
        ] {
            fails_with(&file(&[line, "fn f() {}"]), "no upstream");
        }
        // A string or char literal is not a comment, nor is a raw string or a lifetime.
        for text in [
            "const S: &str = \"// src/main/java/org/orekit/time/X.java\";\n",
            "const S: &str = r#\"/* ported from Orekit */\"#;\n",
            "const B: &[u8] = br\"// org.orekit\";\n",
            "fn f<'a>(x: &'a str) -> char { let _ = x; '\"' }\nconst S: &str = \"// org.orekit\";\n",
            "const C: char = '\\'';\nconst S: &str = \"// org.orekit\";\n",
        ] {
            assert_eq!(check_derived_file(text), Ok(None), "{text}");
        }
    }

    // REUSE-IgnoreStart (fixture licence lines, not this file's licence)
    /// Verifies: ORK-002
    #[test]
    fn duplicate_header_lines_fail() {
        // w6:p1 R3.
        let gpl = "// SPDX-License-Identifier: GPL-3.0-only";
        fails_with(
            &file(&[CP, INST, LIC, gpl, PORT, MODIFIED]),
            "2 SPDX-License-Identifier lines",
        );
        fails_with(
            &file(&[CP, INST, LIC, PORT, MODIFIED, "//! Modified:"]),
            "2 `//! Modified:` lines",
        );
        fails_with(&file(&[CP, INST, INST, LIC, PORT, MODIFIED]), "2 institute");
        // A second licence line after the code counts too.
        fails_with(
            &format!("{}{gpl}\n", good()),
            "2 SPDX-License-Identifier lines",
        );
    }
    // REUSE-IgnoreEnd

    /// Verifies: ORK-002
    #[test]
    fn header_lines_inside_a_fence_do_not_count() {
        fails_with(
            &file(&[CP, INST, LIC, "//! ```text", PORT, MODIFIED, "//! ```"]),
            "no `//! Port of Orekit 14.0",
        );
        fails_with(
            &file(&[CP, INST, LIC, PORT, "//! ```text", MODIFIED, "//! ```"]),
            "no `//! Modified:` line",
        );
        fails_with(
            &file(&[CP, INST, LIC, PORT, MODIFIED, "//! ```text"]),
            "never closed",
        );
    }

    /// Verifies: ORK-002
    #[test]
    fn only_the_crate_build_directory_is_skipped() {
        // w6:p1 R1: a directory named target inside src is scanned.
        let root = scratch("nested-target");
        let krate = root.join("crates/port");
        fs::create_dir_all(krate.join("src/target")).expect("dir");
        fs::create_dir_all(krate.join("target/debug")).expect("dir");
        fs::write(
            krate.join("src/target/x.rs"),
            "// src/main/java/org/orekit/time/X.java\n",
        )
        .expect("write");
        let e = check_crate(&root, &krate).expect_err("nested target scanned");
        assert!(e.iter().any(|p| p.contains("src/target/x.rs")), "{e:?}");
        fs::remove_file(krate.join("src/target/x.rs")).expect("remove");
        fs::write(
            krate.join("target/debug/x.rs"),
            "// src/main/java/org/orekit/time/X.java\n",
        )
        .expect("write");
        assert_eq!(check_crate(&root, &krate).map(|r| r.scanned), Ok(0));
        // Port-crate detection ignores case.
        fs::write(
            krate.join("PARITY-CONTRACT.md"),
            "Parity with OREKIT 14.0\n",
        )
        .expect("write");
        assert!(is_port_crate(&krate));
        let _ = fs::remove_dir_all(&root);
    }
}
