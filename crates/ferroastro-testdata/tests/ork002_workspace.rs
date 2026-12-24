// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-002 on the live workspace (ADR-0021 §8): every upstream-derived file, in any crate,
//! carries its attribution; every port crate has derived files and its attribution test; no crate
//! outside the port lane holds derived code; and NOTICE has the Orekit and Hipparchus sections
//! exactly when derived code needs them. Until the first port crate merges, it finds no derived
//! file and checks that NOTICE does not yet credit code the repository lacks.

use ferroastro_testdata::ork_attribution::{check_workspace_notice, is_port_crate};
use std::path::Path;

/// Verifies: ORK-002
#[test]
fn workspace_attribution_and_notice_sections_hold() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = match check_workspace_notice(&root) {
        Ok(r) => r,
        Err(problems) => panic!("ORK-002 attribution problems: {problems:#?}"),
    };
    // The scan really covered the workspace: far more files than the crate count.
    assert!(
        report.scanned > 100,
        "scanned only {} .rs files",
        report.scanned
    );
    // ferroastro-erfa is a port, but of ERFA, not Orekit: its upstream holders do not make it
    // an Orekit port crate.
    let erfa = root.join("crates/ferroastro-erfa");
    assert!(erfa.join("PORTING.md").is_file());
    assert!(!is_port_crate(&erfa));
    assert!(!report.port_crates.iter().any(|c| c == "ferroastro-erfa"));
}
