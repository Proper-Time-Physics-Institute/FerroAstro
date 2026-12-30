// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! ORK-009: a `ferroastro-refsys` dependency on a ferro-fidelity crate is pinned to a full commit,
//! and `PORTING.md` names that commit.
//!
//! The test walks the crate's non-dev dependencies (`[dependencies]`, `[build-dependencies]` and
//! their `[target.*]` forms), resolves `workspace = true` entries through the root
//! `[workspace.dependencies]`, and follows workspace path dependencies transitively, so a
//! ferro-fidelity crate reached through another FerroAstro crate (the `ferroastro-real` shim,
//! for example) counts too. Every ferro-fidelity git dependency reached must carry a `rev` of
//! 40 hex digits, and that `rev` must appear in `PORTING.md`. The root manifest must also hold no
//! `[patch]` entry for the ferro-fidelity repository or a ferro-fidelity crate, and no `[replace]`
//! entry for a ferro-fidelity crate, since either could send a pinned dependency to a branch or
//! a path.
//!
//! Gaps: dev-dependencies are not followed (tests are not port modules); a ferro-fidelity crate
//! reached through a crates.io dependency is not seen (none is published); the PR-description
//! half of ORK-009's acceptance is a review check, not a test.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a malformed manifest is a test failure with a clear message"
)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// The repository that publishes the ferro-fidelity crates.
const FF_REPO: &str = "Proper-Time-Physics-Institute/ferro-fidelity";

/// Non-dev dependency tables of one manifest, top level and per target.
fn dependency_tables(manifest: &Table) -> Vec<&Table> {
    let keys = ["dependencies", "build-dependencies"];
    let mut out: Vec<&Table> = keys
        .iter()
        .filter_map(|k| manifest.get(*k).and_then(Value::as_table))
        .collect();
    if let Some(targets) = manifest.get("target").and_then(Value::as_table) {
        for t in targets.values().filter_map(Value::as_table) {
            out.extend(
                keys.iter()
                    .filter_map(|k| t.get(*k).and_then(Value::as_table)),
            );
        }
    }
    out
}

/// A dependency entry after `workspace = true` is resolved, and whether it was inherited.
fn resolve<'a>(name: &str, entry: &'a Value, workspace: &'a Table) -> (&'a Value, bool) {
    let inherits = entry
        .as_table()
        .and_then(|t| t.get("workspace"))
        .and_then(Value::as_bool)
        == Some(true);
    if inherits {
        let ws = workspace
            .get(name)
            .unwrap_or_else(|| panic!("{name}: workspace = true but no workspace entry"));
        (ws, true)
    } else {
        (entry, false)
    }
}

/// The ferro-fidelity dependencies reached from `crate_dir`: (name, rev or "" when unpinned).
/// `read` maps a crate directory to its manifest text; `ws_root` is the workspace root.
fn ff_dependencies(
    ws_root: &Path,
    crate_dir: &Path,
    read: &dyn Fn(&Path) -> String,
) -> BTreeSet<(String, String)> {
    let root: Table = read(ws_root).parse().expect("root Cargo.toml");
    let workspace = root
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(Value::as_table)
        .cloned()
        .unwrap_or_default();
    let mut found = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut todo = vec![crate_dir.to_path_buf()];
    while let Some(dir) = todo.pop() {
        if !seen.insert(dir.clone()) {
            continue;
        }
        let manifest: Table = read(&dir)
            .parse()
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for table in dependency_tables(&manifest) {
            for (name, entry) in table {
                let (entry, inherited) = resolve(name, entry, &workspace);
                let Some(t) = entry.as_table() else { continue };
                // a renamed dependency keeps its real name in `package`
                let real = t.get("package").and_then(Value::as_str).unwrap_or(name);
                let git = t.get("git").and_then(Value::as_str).unwrap_or("");
                if git.contains(FF_REPO) || real.starts_with("ferro-fidelity") {
                    let rev = t.get("rev").and_then(Value::as_str).unwrap_or("");
                    found.insert((real.to_owned(), rev.to_owned()));
                } else if let Some(p) = t.get("path").and_then(Value::as_str) {
                    // a workspace entry's path is relative to the root, a crate's to its own dir
                    let base = if inherited { ws_root } else { dir.as_path() };
                    todo.push(normalise(&base.join(p)));
                }
            }
        }
    }
    found
}

/// Remove `.` and `..` components without touching the filesystem.
fn normalise(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Root `[patch]` and `[replace]` entries that could redirect a ferro-fidelity dependency.
fn override_findings(root: &Table) -> Vec<String> {
    let mut out = Vec::new();
    let is_ff = |name: &str, entry: &Value| {
        name.starts_with("ferro-fidelity")
            || entry
                .get("package")
                .and_then(Value::as_str)
                .is_some_and(|p| p.starts_with("ferro-fidelity"))
    };
    if let Some(patch) = root.get("patch").and_then(Value::as_table) {
        for (source, entries) in patch {
            let Some(entries) = entries.as_table() else {
                continue;
            };
            for (name, entry) in entries {
                if source.contains(FF_REPO) || is_ff(name, entry) {
                    out.push(format!("[patch.{source:?}] overrides {name}"));
                }
            }
        }
    }
    if let Some(replace) = root.get("replace").and_then(Value::as_table) {
        for (spec, entry) in replace {
            if is_ff(spec, entry) {
                out.push(format!("[replace] overrides {spec}"));
            }
        }
    }
    out
}

/// The ORK-009 findings for these dependencies against the PORTING.md text.
fn findings(deps: &BTreeSet<(String, String)>, porting: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (name, rev) in deps {
        if rev.len() != 40 || !rev.bytes().all(|b| b.is_ascii_hexdigit()) {
            out.push(format!("{name}: not pinned to a full commit (rev {rev:?})"));
        } else if !porting.contains(rev.as_str()) {
            out.push(format!("{name}: PORTING.md does not name its pin {rev}"));
        }
    }
    out
}

fn read_manifest(dir: &Path) -> String {
    let path = dir.join("Cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Verifies: ORK-009
#[test]
fn every_ferro_fidelity_dependency_is_pinned_and_named_in_porting() {
    let krate = normalise(Path::new(env!("CARGO_MANIFEST_DIR")));
    let root = normalise(&krate.join("../.."));
    let porting = std::fs::read_to_string(krate.join("PORTING.md")).expect("PORTING.md");
    let deps = ff_dependencies(&root, &krate, &read_manifest);
    let mut bad = findings(&deps, &porting);
    let root_manifest: Table = read_manifest(&root).parse().expect("root Cargo.toml");
    bad.extend(override_findings(&root_manifest));
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Verifies: ORK-009
#[test]
fn the_pin_check_sees_direct_inherited_and_transitive_ferro_fidelity_dependencies() {
    // a synthetic workspace: the check must not be vacuous while refsys has no such dependency
    let pin = "0123456789abcdef0123456789abcdef01234567";
    let root = format!(
        "[workspace.dependencies]\n\
         shim = {{ path = \"crates/shim\" }}\n\
         ff-pinned = {{ package = \"ferro-fidelity-interp\", git = \"https://github.com/{FF_REPO}\", rev = \"{pin}\" }}\n"
    );
    let port = format!(
        "[dependencies]\nshim.workspace = true\n\
         [target.'cfg(unix)'.build-dependencies]\n\
         ferro-fidelity-rot = {{ git = \"https://github.com/{FF_REPO}\", branch = \"main\" }}\n\
         [dev-dependencies]\n\
         ferro-fidelity-dev = {{ git = \"https://github.com/{FF_REPO}\" }}\n"
    );
    let shim = "[dependencies]\nff-pinned.workspace = true\n";
    let read = |dir: &Path| -> String {
        match dir.to_str().expect("utf-8 path") {
            "/ws" => root.clone(),
            "/ws/crates/port" => port.clone(),
            "/ws/crates/shim" => shim.to_owned(),
            other => panic!("unexpected manifest {other}"),
        }
    };
    let deps = ff_dependencies(Path::new("/ws"), Path::new("/ws/crates/port"), &read);
    let names: Vec<&str> = deps.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["ferro-fidelity-interp", "ferro-fidelity-rot"]);
    assert_eq!(
        findings(&deps, &format!("pinned at `{pin}`")),
        ["ferro-fidelity-rot: not pinned to a full commit (rev \"\")"]
    );
    assert_eq!(findings(&deps, "no pin named").len(), 2);
}

/// Verifies: ORK-009
#[test]
fn the_pin_check_rejects_patch_and_replace_overrides_of_ferro_fidelity() {
    let root: Table = format!(
        "[patch.\"https://github.com/{FF_REPO}\"]\n\
         ferro-fidelity-interp = {{ path = \"../ff/interp\" }}\n\
         [patch.crates-io]\n\
         alias = {{ package = \"ferro-fidelity-rot\", git = \"https://example.org/x\" }}\n\
         other = {{ path = \"../other\" }}\n\
         [replace]\n\
         \"ferro-fidelity-fft:0.1.0\" = {{ path = \"../ff/fft\" }}\n\
         \"serde:1.0.0\" = {{ path = \"../serde\" }}\n"
    )
    .parse()
    .expect("synthetic root");
    let bad = override_findings(&root);
    assert_eq!(bad.len(), 3, "{bad:#?}");
    assert_eq!(override_findings(&Table::new()), Vec::<String>::new());
}
