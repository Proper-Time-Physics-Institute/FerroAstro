// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 on the live workspace: every Orekit-derived file in any crate carries its attribution,
//! and NOTICE has the Orekit and Hipparchus sections exactly when derived code needs them
//! (ADR-0021 §8). Until the first port crate merges, this checks that no crate has a derived file
//! with an incomplete header and that NOTICE does not yet credit code the repository lacks.

use ferroastro_testdata::ork_attribution::check_workspace_notice;
use std::path::Path;

/// Verifies: ORK-002
#[test]
fn workspace_attribution_and_notice_sections_hold() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Err(problems) = check_workspace_notice(&root) {
        panic!("ORK-002 attribution problems: {problems:#?}");
    }
}
