// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 attribution checks for this port crate (ADR-0021 §8).
//!
//! The first two tests run the shared detector of `ferroastro-testdata`. The third compares the
//! NOTICE section "Third-party code: Orekit 14.0" byte for byte, because the shared detector only asks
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
//! The third test closes the NOTICE gaps for the Orekit section only: it compares the whole
//! section (its prose and Orekit's quoted `NOTICE.txt`) byte for byte with a text held in the
//! test, and checks that its "Derived crates:" list names exactly the crates the shared detector
//! finds.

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

// REUSE-IgnoreStart (NOTICE text quoted for comparison, including Orekit's NOTICE; not this
// file's copyright)
/// The Orekit section of NOTICE, byte for byte: everything after the rule line below its heading,
/// to the end of NOTICE (or to the rule line above the next "Third-party code:" heading). It holds
/// the prose and Orekit 14.0's `NOTICE.txt`, reproduced verbatim with each line indented by four
/// spaces (Apache-2.0 section 4(d)). A change to either side fails this test, so the two are
/// edited together.
const EXPECTED_SECTION: &str = "
The crate ferroastro-refsys contains code translated from Orekit 14.0
(https://gitlab.orekit.org/orekit/orekit, tag 14.0, commit
884e7fdd3d818bbc119f72964bc22e58d46bd685), licensed under the Apache License,
Version 2.0 (LICENSES/Apache-2.0.txt). The translated files keep the copyright
lines of their Java sources and say they were modified (Apache-2.0 section
4(b)); crates/ferroastro-refsys/PORTING.md lists them. Derived crates:
ferroastro-refsys. Orekit's NOTICE.txt follows, verbatim (section 4(d)):

    OREKIT
    Copyright 2002-2026 CS GROUP

    This product includes software developed by
    CS GROUP (https://www.cs-soprasteria.com/en/)

    This product includes software developed by
    Bruce R. Bowman (HQ AFSPC, Space Analysis Division)

    This product includes software developed by
    Luc Maisonobe (Thales Alenia Space)

    This product includes software translated from original work developed by
    David A. Vallado, Paul Crawford, Richard Hujsak, T.S. Kelso

    This product includes software translated from original work developed by
    Felix R. Hoots, Ronald L. Roehrich

    This product includes software translated from original work developed by
    R. Biancale, S. Bruinsma (CNES)

    This product includes data computed by
    P. Gégout (CNRS / UMR5563 - GET)

    This product includes software translated from original work developed by
    Mickaël Gastineau (CNRS - Observatoire de Paris - IMCCE)

    This product includes software translated from original work developed by
    The Apache Software Foundation (https://www.apache.org/)

    This product depends on software developed by
    The Apache Software Foundation (https://www.apache.org/)

    This product depends on software developed by
    The Hipparchus project (https://hipparchus.org/)

    This product includes software translated from original work developed by
    M. Picone, A.E. Hedin, D. Drob (Naval Research Laboratory)

    This product includes software translated from original work developed by
    Dominik Brodowski

    This product includes software translated from original work developed by
    Duncan Agnew and copyright 2008 IERS Conventions center
";
// REUSE-IgnoreEnd

/// The Orekit section of `notice`: the bytes after its heading's closing rule line, up to the
/// next section's opening rule line or the end of NOTICE. Panics unless the heading occurs once,
/// on a line of its own, between two rule lines.
fn orekit_section(notice: &str) -> &str {
    let opening = format!("\n{RULE}\n{HEADING}\n{RULE}\n");
    assert_eq!(
        notice.matches(HEADING).count(),
        1,
        "the heading text must occur exactly once"
    );
    let (_, body) = notice
        .split_once(&opening)
        .expect("the heading on a line of its own between two rule lines");
    let next = format!("\n{RULE}\nThird-party code:");
    body.find(&next).map_or(body, |end| &body[..=end])
}

/// Verifies: ORK-002
#[test]
fn notice_orekit_section_matches_in_full() {
    let krate = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = krate.join("../..");
    let notice = std::fs::read_to_string(root.join("NOTICE")).expect("NOTICE");
    let section = orekit_section(&notice);

    // the whole section, byte for byte; on a mismatch, name the first differing line
    if section != EXPECTED_SECTION {
        let first = section
            .lines()
            .zip(EXPECTED_SECTION.lines())
            .position(|(got, want)| got != want);
        panic!(
            "the NOTICE Orekit section differs from the expected text (first differing line: {first:?}, \
             {} lines against {}, {} bytes against {})",
            section.lines().count(),
            EXPECTED_SECTION.lines().count(),
            section.len(),
            EXPECTED_SECTION.len()
        );
    }

    // the files the section names exist
    for file in [
        "LICENSES/Apache-2.0.txt",
        "crates/ferroastro-refsys/PORTING.md",
    ] {
        assert!(
            root.join(file).is_file(),
            "{file} named in NOTICE is missing"
        );
    }

    // "Derived crates:" lists exactly the crates that hold Orekit-derived files, so a new
    // derived crate fails this test until NOTICE and the expected text both name it
    let report = check_workspace_notice(&root).unwrap_or_else(|p| panic!("{p:#?}"));
    let prose = section.split("\n\n").next().expect("the prose paragraph");
    let listed = prose
        .replace('\n', " ")
        .split("Derived crates:")
        .nth(1)
        .and_then(|rest| rest.split_once('.').map(|(list, _)| list.to_owned()))
        .expect("a 'Derived crates:' list ending in a full stop");
    let mut listed: Vec<String> = listed.split(',').map(|c| c.trim().to_owned()).collect();
    listed.sort();
    let mut derived = report.crates.clone();
    derived.sort();
    derived.dedup();
    assert_eq!(listed, derived, "NOTICE 'Derived crates:' list");
}
