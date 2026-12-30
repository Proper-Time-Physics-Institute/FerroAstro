// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 attribution checks for this port crate (ADR-0021 §8).
//!
//! The first two tests run the shared detector of `ferroastro-testdata`. The third compares the
//! NOTICE section "Third-party code: Orekit 14.0" in full, because the shared detector only asks
//! that section to contain four tokens (the version, the short commit, the copyright years and
//! the derived crate names).
//!
//! Gaps that remain in the shared detector (`ferroastro_testdata::ork_attribution`), recorded
//! here and in PORTING.md rather than fixed in this crate's tests:
//! - a derived file is found only by its header or by a comment that names the upstream project
//!   next to a porting phrase; a derived file with neither is invisible to every check (review
//!   and the licence-grant record are the only defence);
//! - a crate counts as a port crate when its PORTING.md or PARITY-CONTRACT.md contains the word
//!   "orekit" anywhere, so a crate that only mentions Orekit is classed as one;
//! - its NOTICE section lookup takes the first occurrence of the heading text and ends the
//!   section at the next "Third-party code:" anywhere, so prose that repeats either phrase moves
//!   the section bounds;
//! - its NOTICE tokens are substring matches, so a derived crate's name is satisfied by any
//!   mention (a path, for example), not by the "Derived crates:" list;
//! - its Hipparchus section check excludes one notice by a single name ("Ulf Adams").
//!
//! The third test closes the NOTICE gaps for the Orekit section only. Its own gap: the prose
//! before the "Derived crates:" list is checked for required phrases, not compared in full, so
//! added prose there passes; the list and the sentence after it are compared exactly.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a NOTICE mismatch is a test failure with the offending line in its message"
)]

use ferroastro_testdata::ork_attribution::{check_crate, check_workspace_notice};
use std::path::Path;

/// Verifies: ORK-002
#[test]
fn every_derived_file_carries_its_orekit_attribution() {
    let krate = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(p) = check_crate(&krate.join("../.."), krate) {
        panic!("{p:#?}");
    }
}

/// Verifies: ORK-002
#[test]
fn notice_carries_the_orekit_sections_exactly_when_due() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Err(p) = check_workspace_notice(&root) {
        panic!("{p:#?}");
    }
}

/// The heading line of the Orekit section.
const HEADING: &str = "Third-party code: Orekit 14.0";
/// The rule line above and below each section heading.
const RULE: &str =
    "--------------------------------------------------------------------------------";
/// The Orekit commit of the port (PORTING.md, "Provenance and licence").
const OREKIT_COMMIT: &str = "884e7fdd3d818bbc119f72964bc22e58d46bd685";

// REUSE-IgnoreStart (Orekit's NOTICE text, quoted for comparison; not this file's copyright)
/// Orekit 14.0's `NOTICE.txt`, which NOTICE reproduces verbatim, each line indented by four
/// spaces (Apache-2.0 section 4(d)). Blank lines are `""`. Copied from the NOTICE merged with the
/// first O2 unit; a change to either side fails this test, so the two are edited together.
const OREKIT_NOTICE: [&str; 44] = [
    "OREKIT",
    "Copyright 2002-2026 CS GROUP",
    "",
    "This product includes software developed by",
    "CS GROUP (https://www.cs-soprasteria.com/en/)",
    "",
    "This product includes software developed by",
    "Bruce R. Bowman (HQ AFSPC, Space Analysis Division)",
    "",
    "This product includes software developed by",
    "Luc Maisonobe (Thales Alenia Space)",
    "",
    "This product includes software translated from original work developed by",
    "David A. Vallado, Paul Crawford, Richard Hujsak, T.S. Kelso",
    "",
    "This product includes software translated from original work developed by",
    "Felix R. Hoots, Ronald L. Roehrich",
    "",
    "This product includes software translated from original work developed by",
    "R. Biancale, S. Bruinsma (CNES)",
    "",
    "This product includes data computed by",
    "P. Gégout (CNRS / UMR5563 - GET)",
    "",
    "This product includes software translated from original work developed by",
    "Mickaël Gastineau (CNRS - Observatoire de Paris - IMCCE)",
    "",
    "This product includes software translated from original work developed by",
    "The Apache Software Foundation (https://www.apache.org/)",
    "",
    "This product depends on software developed by",
    "The Apache Software Foundation (https://www.apache.org/)",
    "",
    "This product depends on software developed by",
    "The Hipparchus project (https://hipparchus.org/)",
    "",
    "This product includes software translated from original work developed by",
    "M. Picone, A.E. Hedin, D. Drob (Naval Research Laboratory)",
    "",
    "This product includes software translated from original work developed by",
    "Dominik Brodowski",
    "",
    "This product includes software translated from original work developed by",
    "Duncan Agnew and copyright 2008 IERS Conventions center",
];
// REUSE-IgnoreEnd

/// The lines of the Orekit section: after its heading's closing rule, up to the next section's
/// opening rule or the end of NOTICE. Panics unless the heading occurs once, on a line of its
/// own, between two rules.
fn orekit_section(notice: &str) -> Vec<&str> {
    let lines: Vec<&str> = notice.lines().collect();
    let at: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == HEADING).collect();
    assert_eq!(at.len(), 1, "the heading line must occur exactly once");
    let h = at[0];
    assert!(
        h > 0 && lines.get(h - 1) == Some(&RULE) && lines.get(h + 1) == Some(&RULE),
        "the heading must stand between two rule lines"
    );
    let body = &lines[h + 2..];
    let end = (0..body.len())
        .find(|&i| {
            body[i] == RULE
                && body
                    .get(i + 1)
                    .is_some_and(|n| n.starts_with("Third-party code:"))
        })
        .unwrap_or(body.len());
    body[..end].to_vec()
}

/// Verifies: ORK-002
#[test]
fn notice_orekit_section_matches_in_full() {
    let krate = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = krate.join("../..");
    let notice = std::fs::read_to_string(root.join("NOTICE")).expect("NOTICE");
    let section = orekit_section(&notice);

    // the section splits into the prose paragraph and the indented Orekit NOTICE
    let start = section
        .iter()
        .position(|l| l.starts_with("    "))
        .expect("an indented block (Orekit's NOTICE)");
    let prose = section[..start].join(" ");
    let mut quoted: Vec<&str> = section[start..].to_vec();
    while quoted.last() == Some(&"") {
        quoted.pop();
    }

    // the prose names the full source, the licence and the sections of Apache-2.0 it meets
    for needed in [
        "https://gitlab.orekit.org/orekit/orekit",
        "tag 14.0",
        OREKIT_COMMIT,
        "Apache License, Version 2.0",
        "LICENSES/Apache-2.0.txt",
        "section 4(b)",
        "crates/ferroastro-refsys/PORTING.md",
        "section 4(d)",
    ] {
        assert!(prose.contains(needed), "the prose lacks {needed:?}");
    }
    for file in [
        "LICENSES/Apache-2.0.txt",
        "crates/ferroastro-refsys/PORTING.md",
    ] {
        assert!(
            root.join(file).is_file(),
            "{file} named in NOTICE is missing"
        );
    }

    // "Derived crates:" lists exactly the crates that hold Orekit-derived files
    let report = check_workspace_notice(&root).unwrap_or_else(|p| panic!("{p:#?}"));
    let (listed, tail) = prose
        .split("Derived crates:")
        .nth(1)
        .and_then(|rest| rest.split_once('.'))
        .expect("a 'Derived crates:' list ending in a full stop");
    // nothing but the lead-in to the quoted NOTICE may follow the list
    assert_eq!(
        tail.trim(),
        "Orekit's NOTICE.txt follows, verbatim (section 4(d)):",
        "NOTICE text after the 'Derived crates:' list"
    );
    let mut listed: Vec<String> = listed.split(',').map(|c| c.trim().to_owned()).collect();
    listed.sort();
    let mut derived = report.crates.clone();
    derived.sort();
    derived.dedup();
    assert_eq!(listed, derived, "NOTICE 'Derived crates:' list");

    // the Orekit NOTICE, line by line, indented by four spaces
    assert_eq!(
        quoted.len(),
        OREKIT_NOTICE.len(),
        "line count of the quoted NOTICE"
    );
    for (i, (got, want)) in quoted.iter().zip(OREKIT_NOTICE).enumerate() {
        let got = if want.is_empty() {
            *got
        } else {
            got.strip_prefix("    ")
                .unwrap_or_else(|| panic!("quoted line {} is not indented: {got:?}", i + 1))
        };
        assert_eq!(got, want, "quoted NOTICE line {}", i + 1);
    }
}
