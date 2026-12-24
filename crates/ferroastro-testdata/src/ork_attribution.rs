// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 attribution checks for the Orekit port crates (ADR-0021 §8): the template that each
//! port crate's attribution test calls.
//!
//! A Rust file is **derived from Orekit** when its module docs, outside fenced code blocks, hold
//! the "Port of" line of the header below or name an upstream Java path (the header template of
//! ADR-0021 §8). [`check_derived_file`] enforces that header on one file, [`check_crate`] on every
//! `.rs` file under a crate's `src/` together with the crate's `PORTING.md`, and
//! [`check_workspace_notice`] the NOTICE sections, which must appear in the first PR that merges
//! derived code and not before.
//!
//! The per-file header, in this order (ADR-0021 §8, "Per-file provenance"):
//!
//! ```text
//! // SPDX-FileCopyrightText: <each Copyright line of the Java header, verbatim>
//! // SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
//! // SPDX-License-Identifier: Apache-2.0
//! //! Port of Orekit 14.0 `src/main/java/org/orekit/<path>.java`.
//! //! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.
//! ```
//!
//! The licence expression may be `Apache-2.0 AND <id>` for a file with terms beyond Apache-2.0;
//! a `LicenseRef-<name>` then needs `LICENSES/LicenseRef-<name>.txt`. A file derived from one of
//! the Hipparchus-based Orekit files that ADR-0021 §8 lists (see [`is_hipparchus_based`]) repeats
//! the Orekit file's Hipparchus statement in its module docs, so the word "Hipparchus" must appear
//! there.
//!
//! **Template.** Each port crate copies this file to `tests/ork002_attribution.rs`, with
//! `ferroastro-testdata` as a dev-dependency:
//!
//! ```text
//! // SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
//! // SPDX-License-Identifier: Apache-2.0
//! //! ORK-002 attribution checks for this port crate (ADR-0021 §8).
//!
//! use ferroastro_testdata::ork_attribution::{check_crate, check_workspace_notice};
//! use std::path::Path;
//!
//! /// Verifies: ORK-002
//! #[test]
//! fn every_derived_file_carries_its_orekit_attribution() {
//!     let krate = Path::new(env!("CARGO_MANIFEST_DIR"));
//!     let report = check_crate(&krate.join("../.."), krate).unwrap_or_else(|p| panic!("{p:#?}"));
//!     assert!(report.derived > 0, "a port crate has at least one derived file");
//! }
//!
//! /// Verifies: ORK-002
//! #[test]
//! fn notice_carries_the_orekit_sections_exactly_when_due() {
//!     let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
//!     check_workspace_notice(&root).unwrap_or_else(|p| panic!("{p:#?}"));
//! }
//! ```

use std::fs;
use std::path::{Path, PathBuf};

// REUSE-IgnoreStart (searched-for text, not this file's copyright or licence)
const COPYRIGHT_PREFIX: &str = "// SPDX-FileCopyrightText: ";
const LICENCE_PREFIX: &str = "// SPDX-License-Identifier: ";
// REUSE-IgnoreEnd
const INSTITUTE: &str = "Proper-Time Physics Institute";
const PORT_PREFIX: &str = "//! Port of Orekit 14.0 `src/main/java/org/orekit/";
const PORT_SUFFIX: &str = ".java`.";
const MODIFIED_PREFIX: &str = "//! Modified:";
const UPSTREAM_ROOT: &str = "src/main/java/org/orekit/";

/// NOTICE section required from the first PR that merges Orekit-derived code (ADR-0021 §8).
pub const NOTICE_OREKIT_SECTION: &str = "Third-party code: Orekit 14.0";
/// NOTICE section required from the first PR that merges a file derived from a Hipparchus-based
/// Orekit file (ADR-0021 §8).
pub const NOTICE_HIPPARCHUS_SECTION: &str =
    "Third-party code: Hipparchus 5.0 notices carried through Orekit 14.0";

/// Orekit 14.0 files (relative to `src/main/java/org/orekit/`) that state, file by file, that they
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

/// Packages whose `package-info.java` makes the package-level statement (ADR-0021 §8). The ADR
/// treats their whole low-level layer like the eleven files; this check treats every file in
/// them so, which errs towards carrying the Hipparchus notices.
const HIPPARCHUS_PACKAGES: [&str; 2] = ["propagation/events/", "propagation/sampling/"];

/// The provenance a derived file states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedFile {
    /// Upstream path relative to `src/main/java/org/orekit/`, ending in `.java`.
    pub upstream: String,
    /// The SPDX licence expression.
    pub licence: String,
}

/// What [`check_crate`] found in a crate that passes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrateReport {
    /// Number of derived files.
    pub derived: usize,
    /// Number of derived files based on Hipparchus code ([`is_hipparchus_based`]).
    pub hipparchus_based: usize,
}

/// Whether an upstream path (relative to `src/main/java/org/orekit/`) is one of the Orekit files
/// that ADR-0021 §8 lists as based on Hipparchus code, file by file or by package.
#[must_use]
pub fn is_hipparchus_based(upstream: &str) -> bool {
    HIPPARCHUS_FILES.contains(&upstream)
        || HIPPARCHUS_PACKAGES.iter().any(|p| upstream.starts_with(p))
}

/// Whether the module docs, outside fenced code blocks, contain a `Port of Orekit` line or an
/// `org/orekit/` upstream path. Fenced blocks are skipped so that documentation showing the header
/// template (as this module's does) is not taken for a derived file.
fn docs_mention_orekit(lines: &[&str]) -> bool {
    let mut in_fence = false;
    for l in lines {
        let Some(doc) = l.strip_prefix("//!") else {
            continue;
        };
        if doc.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence && (doc.contains("Port of Orekit") || doc.contains(UPSTREAM_ROOT)) {
            return true;
        }
    }
    false
}

/// Header order: upstream copyrights (the last one), institute, licence, Port line, Modified line.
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

/// Checks the ORK-002 header of one Rust file.
///
/// Returns `Ok(None)` for a file that is not derived from Orekit (no `Port of Orekit` line and no
/// `org/orekit/` path in its module docs), `Ok(Some(_))` for a derived file whose header is
/// complete, and `Err` with every problem found otherwise.
///
/// # Errors
/// Each missing, malformed or misordered header line, as one message per problem.
pub fn check_derived_file(text: &str) -> Result<Option<DerivedFile>, Vec<String>> {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    if !docs_mention_orekit(&lines) {
        return Ok(None);
    }
    let mut problems = Vec::new();
    let find = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));

    let institute = find(&|l| l.starts_with(COPYRIGHT_PREFIX) && l.ends_with(INSTITUTE));
    let upstream_copyrights: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with(COPYRIGHT_PREFIX) && !l.ends_with(INSTITUTE))
        .map(|(i, _)| i)
        .collect();
    let licence = find(&|l| l.starts_with(LICENCE_PREFIX));
    let port = find(&|l| l.starts_with(PORT_PREFIX));
    let modified = find(&|l| l.starts_with(MODIFIED_PREFIX));

    if upstream_copyrights.is_empty() {
        problems.push(
            "no upstream SPDX-FileCopyrightText line (the Java header's Copyright lines, or the \
             ADR-0021 §8 fallback)"
                .to_owned(),
        );
    }
    if institute.is_none() {
        problems.push(format!(
            "no SPDX-FileCopyrightText line for the {INSTITUTE}"
        ));
    }
    let licence_expr = licence
        .and_then(|i| lines.get(i))
        .and_then(|l| l.strip_prefix(LICENCE_PREFIX))
        .map(str::trim);
    match licence_expr {
        None => problems.push("no SPDX-License-Identifier line".to_owned()),
        Some(e) if e != "Apache-2.0" && !e.starts_with("Apache-2.0 AND ") => {
            problems.push(format!(
                "licence expression {e:?} is not `Apache-2.0` or `Apache-2.0 AND <id>`"
            ));
        }
        Some(_) => {}
    }
    let upstream = port
        .and_then(|i| lines.get(i))
        .and_then(|l| l.strip_prefix(PORT_PREFIX))
        .and_then(|rest| rest.strip_suffix(PORT_SUFFIX))
        .map(|p| format!("{p}.java"));
    match (port, &upstream) {
        (None, _) => problems.push(
            "no `//! Port of Orekit 14.0 `src/main/java/org/orekit/<path>.java`.` line".to_owned(),
        ),
        (Some(_), None) => {
            problems.push(
                "the Port of Orekit line does not end in `.java`.` after the path".to_owned(),
            );
        }
        (Some(_), Some(p)) if p == ".java" || p.contains("..") => {
            problems.push(format!(
                "upstream path {p:?} is not a file under {UPSTREAM_ROOT}"
            ));
        }
        _ => {}
    }
    if modified.is_none() {
        problems.push("no `//! Modified:` line".to_owned());
    }

    order_problems(
        [
            upstream_copyrights.last().copied(),
            institute,
            licence,
            port,
            modified,
        ],
        &mut problems,
    );

    if let Some(p) = &upstream {
        if is_hipparchus_based(p)
            && !lines
                .iter()
                .any(|l| l.starts_with("//!") && l.contains("Hipparchus"))
        {
            problems.push(format!(
                "{p} is based on Hipparchus code (ADR-0021 §8): its module docs must repeat the \
                 Orekit file's Hipparchus statement"
            ));
        }
    }

    match (problems.is_empty(), upstream, licence_expr) {
        (true, Some(upstream), Some(licence)) => Ok(Some(DerivedFile {
            upstream,
            licence: licence.to_owned(),
        })),
        _ => Err(problems),
    }
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>, problems: &mut Vec<String>) {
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
            rust_files(&path, out, problems);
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

/// Checks every `.rs` file under `crate_dir/src`, the crate's `PORTING.md` and the `LICENSES/`
/// texts that derived files name, for the workspace at `root`.
///
/// `PORTING.md` must exist when the crate has a derived file, and must name each derived file's
/// upstream path.
///
/// # Errors
/// Every problem found, each prefixed with the file it concerns.
pub fn check_crate(root: &Path, crate_dir: &Path) -> Result<CrateReport, Vec<String>> {
    let mut problems = Vec::new();
    let mut files = Vec::new();
    rust_files(&crate_dir.join("src"), &mut files, &mut problems);
    files.sort();
    let mut report = CrateReport::default();
    let mut upstreams = Vec::new();
    for path in &files {
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                problems.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        match check_derived_file(&text) {
            Ok(None) => {}
            Ok(Some(d)) => {
                report.derived += 1;
                if is_hipparchus_based(&d.upstream) {
                    report.hipparchus_based += 1;
                }
                for r in licence_refs(&d.licence) {
                    if !root.join("LICENSES").join(format!("{r}.txt")).is_file() {
                        problems.push(format!("{}: LICENSES/{r}.txt is missing", path.display()));
                    }
                }
                upstreams.push((path.clone(), d.upstream));
            }
            Err(ps) => problems.extend(ps.into_iter().map(|p| format!("{}: {p}", path.display()))),
        }
    }
    if !upstreams.is_empty() {
        match fs::read_to_string(crate_dir.join("PORTING.md")) {
            Ok(porting) => {
                for (path, up) in &upstreams {
                    if !porting.contains(up.as_str()) {
                        problems.push(format!(
                            "{}: PORTING.md does not map it to {up}",
                            path.display()
                        ));
                    }
                }
            }
            Err(e) => problems.push(format!("{}: {e}", crate_dir.join("PORTING.md").display())),
        }
    }
    if problems.is_empty() {
        Ok(report)
    } else {
        Err(problems)
    }
}

/// Checks the NOTICE sections against the derived code present: the Orekit section exists exactly
/// when some derived file exists, and the Hipparchus section exactly when some derived file is
/// based on Hipparchus code (ADR-0021 §8, "NOTICE": "in the first PR that merges code derived from
/// Orekit, not before").
///
/// # Errors
/// A message for each section that is missing or present too early.
pub fn check_notice(notice: &str, report: &CrateReport) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    for (section, due) in [
        (NOTICE_OREKIT_SECTION, report.derived > 0),
        (NOTICE_HIPPARCHUS_SECTION, report.hipparchus_based > 0),
    ] {
        match (notice.contains(section), due) {
            (false, true) => problems.push(format!("NOTICE lacks the section {section:?}")),
            (true, false) => problems.push(format!(
                "NOTICE has the section {section:?} but no derived file needs it yet"
            )),
            _ => {}
        }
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
    // Built with `concat!` so that no fixture line starts a source line with `//!`.
    const GOOD: &str = concat!(
        "// SPDX-FileCopyrightText: 2002-2025 CS GROUP\n",
        "// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute\n",
        "// SPDX-License-Identifier: Apache-2.0\n",
        "//! Port of Orekit 14.0 `src/main/java/org/orekit/time/TimeOffset.java`.\n",
        "//! Modified: translated from Java to Rust by the Proper-Time Physics Institute, 2026.\n",
        "\n",
        "pub struct TimeOffset;\n",
    );
    const OWN: &str = concat!(
        "// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute\n",
        "// SPDX-License-Identifier: Apache-2.0\n",
        "//! FerroAstro's own module.\n",
    );
    // REUSE-IgnoreEnd

    fn without(line_start: &str) -> String {
        let mut out = String::new();
        for l in GOOD.lines().filter(|l| !l.starts_with(line_start)) {
            out.push_str(l);
            out.push('\n');
        }
        out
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

    /// Verifies: ORK-002
    #[test]
    fn a_complete_header_passes_and_names_its_source() {
        let d = check_derived_file(GOOD)
            .expect("complete header")
            .expect("derived");
        assert_eq!(d.upstream, "time/TimeOffset.java");
        assert_eq!(d.licence, "Apache-2.0");
    }

    /// Verifies: ORK-002
    #[test]
    fn a_file_of_our_own_is_not_derived() {
        assert_eq!(check_derived_file(OWN), Ok(None));
    }

    /// Verifies: ORK-002
    #[test]
    fn each_missing_header_line_fails() {
        fails_with(&without("// SPDX-FileCopyrightText: 2002"), "no upstream");
        fails_with(
            &without("// SPDX-FileCopyrightText: 2026"),
            "for the Proper-Time",
        );
        fails_with(
            &without("// SPDX-License-Identifier"),
            "no SPDX-License-Identifier",
        );
        fails_with(&without("//! Modified"), "no `//! Modified:` line");
        // Without its Port line, a file that still names an org/orekit path is flagged.
        let no_port = without("//! Port of").replace(
            "//! Modified:",
            "//! From src/main/java/org/orekit/time/TimeOffset.java.\n//! Modified:",
        );
        fails_with(&no_port, "no `//! Port of Orekit 14.0");
    }

    /// Verifies: ORK-002
    #[test]
    fn misordered_or_malformed_lines_fail() {
        let swapped = GOOD.replacen(
            "// SPDX-FileCopyrightText: 2002-2025 CS GROUP\n// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute",
            "// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute\n// SPDX-FileCopyrightText: 2002-2025 CS GROUP",
            1,
        );
        fails_with(&swapped, "upstream copyright lines must come before");
        fails_with(
            &GOOD.replace("Apache-2.0\n", "MIT\n"),
            "is not `Apache-2.0`",
        );
        fails_with(
            &GOOD.replace("TimeOffset.java`.", "TimeOffset`."),
            "does not end in",
        );
        fails_with(
            &GOOD.replace("time/TimeOffset.java", "../x.java"),
            "is not a file under",
        );
    }

    /// Verifies: ORK-002
    #[test]
    fn a_hipparchus_based_file_must_repeat_the_statement() {
        let ev = GOOD.replace("time/TimeOffset.java", "propagation/events/EventState.java");
        fails_with(&ev, "based on Hipparchus code");
        let ok = ev.replace(
            "//! Modified:",
            "//! The Orekit file states it is heavily based on Hipparchus's EventState.\n//! Modified:",
        );
        assert!(check_derived_file(&ok).is_ok_and(|d| d.is_some()));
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
    fn notice_sections_appear_exactly_when_due() {
        let none = CrateReport::default();
        let one = CrateReport {
            derived: 1,
            hipparchus_based: 0,
        };
        let hip = CrateReport {
            derived: 1,
            hipparchus_based: 1,
        };
        assert!(check_notice("", &none).is_ok());
        assert!(check_notice(NOTICE_OREKIT_SECTION, &none).is_err());
        assert!(check_notice("", &one).is_err());
        assert!(check_notice(NOTICE_OREKIT_SECTION, &one).is_ok());
        assert!(check_notice(NOTICE_OREKIT_SECTION, &hip).is_err());
        let both = format!("{NOTICE_OREKIT_SECTION}\n{NOTICE_HIPPARCHUS_SECTION}");
        assert!(check_notice(&both, &hip).is_ok());
        assert!(check_notice(&both, &one).is_err());
    }

    fn scratch(name: &str) -> PathBuf {
        let base = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
            PathBuf::from,
        );
        let dir = base.join("ork002-fixtures").join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("crates/port/src/time")).expect("scratch dir");
        fs::create_dir_all(dir.join("LICENSES")).expect("scratch dir");
        dir
    }

    /// Verifies: ORK-002
    #[test]
    fn a_crate_needs_porting_md_and_its_licence_texts() {
        let root = scratch("crate");
        let krate = root.join("crates/port");
        fs::write(krate.join("src/lib.rs"), OWN).expect("write");
        fs::write(krate.join("src/time/offset.rs"), GOOD).expect("write");
        let e = check_crate(&root, &krate).expect_err("no PORTING.md");
        assert!(e.iter().any(|p| p.contains("PORTING.md")), "{e:?}");
        fs::write(
            krate.join("PORTING.md"),
            "| offset.rs | other/File.java |\n",
        )
        .expect("write");
        let e = check_crate(&root, &krate).expect_err("wrong mapping");
        assert!(
            e.iter()
                .any(|p| p.contains("does not map it to time/TimeOffset.java")),
            "{e:?}"
        );
        fs::write(
            krate.join("PORTING.md"),
            "| offset.rs | time/TimeOffset.java |\n",
        )
        .expect("write");
        assert_eq!(
            check_crate(&root, &krate),
            Ok(CrateReport {
                derived: 1,
                hipparchus_based: 0
            })
        );
        let mit = GOOD.replace("Apache-2.0\n", "Apache-2.0 AND LicenseRef-Laas2015\n");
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
    fn the_workspace_check_sums_crates_and_reads_notice() {
        let root = scratch("workspace");
        let krate = root.join("crates/port");
        fs::write(krate.join("src/lib.rs"), OWN).expect("write");
        fs::write(root.join("NOTICE"), "FerroAstro\n").expect("write");
        assert_eq!(check_workspace_notice(&root), Ok(CrateReport::default()));
        fs::write(krate.join("src/time/offset.rs"), GOOD).expect("write");
        fs::write(krate.join("PORTING.md"), "time/TimeOffset.java\n").expect("write");
        let e = check_workspace_notice(&root).expect_err("NOTICE section missing");
        assert!(e.iter().any(|p| p.contains(NOTICE_OREKIT_SECTION)), "{e:?}");
        fs::write(
            root.join("NOTICE"),
            format!("FerroAstro\n{NOTICE_OREKIT_SECTION}\n"),
        )
        .expect("write");
        assert!(check_workspace_notice(&root).is_ok());
        let _ = fs::remove_dir_all(&root);
    }
}
