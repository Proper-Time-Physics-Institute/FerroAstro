// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 attribution checks for this port crate (ADR-0021 §8).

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
