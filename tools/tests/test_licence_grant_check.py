# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Tests for the Orekit-lane licence-grant check (``licence_grant_check.py``).

The fixtures are small invented Java headers written here, not Orekit source.
"""

from __future__ import annotations

import os
from pathlib import Path

import pytest

import licence_grant_check as lgc

GRANT = """/* Copyright 2026 Example Holder
 * Licensed to Example Org under one or more
 * contributor license agreements.
 * Example Org licenses this file to You under the Apache License, Version 2.0
 * (the "License"); you may not use this file except in compliance with
 * the License.  You may obtain a copy of the License at
 *
 *   http://www.apache.org/licenses/LICENSE-2.0
 */
"""
ASF = GRANT.replace("Licensed to Example Org", "Licensed to the Apache Software Foundation (ASF)")
BODY = "package org.example.demo;\n\npublic class Demo {\n}\n"


def write(root: Path, rel: str, text: str) -> str:
    """Write one fixture file under ``root`` and return its relative path."""
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return rel


def checks(findings: list[lgc.Finding]) -> list[str]:
    """Return the names of the checks that flagged."""
    return [f.check for f in findings]


# Verifies: ORK-001
def test_clean_header_passes_every_check() -> None:
    """Positive control: a plain grant header raises no finding."""
    assert lgc.check_text("Demo.java", GRANT + BODY) == []


# Verifies: ORK-001
@pytest.mark.parametrize(
    "text",
    [
        BODY,  # no header at all
        GRANT.replace("Version 2.0", "Version 1.1") + BODY,  # another licence version
        GRANT.replace("www.apache.org/licenses/LICENSE-2.0", "example.org") + BODY,  # no URL
        BODY + GRANT,  # the grant only after `package` does not count
    ],
)
def test_missing_grant_is_flagged(text: str) -> None:
    """Check 1 flags a header that lacks the grant before `package`."""
    assert checks(lgc.check_text("Demo.java", text)) == ["grant"]


# Verifies: ORK-001
@pytest.mark.parametrize(
    "extra",
    [
        "// MIT License, Copyright (c) 2026 Somebody\n",
        "/* Redistribution and use in source and binary forms are permitted */\n",
        "// Permission is hereby granted, free of charge\n",
        "// derived from GPL code\n",
        "// Example Software License applies\n",
        "// All Rights Reserved\n",
        "// see LicenseRef-Example\n",
        "// adapted from BSD-licensed code\n",
        "// part of the GNU Scientific Library\n",
        "// shared under Creative Commons terms\n",
        "// figure released as CC-BY 4.0\n",
        "// figure released as CC BY 4.0\n",
        "// covered by the example software licence\n",
        "// All rights reserved\n",  # lower-case r forms; the ADR pattern keeps "All"
    ],
)
def test_other_licence_text_is_flagged(extra: str) -> None:
    """Check 2 flags licence or permission text beyond the grant."""
    findings = lgc.check_text("Demo.java", GRANT + extra + BODY)
    assert checks(findings) == ["keywords"]


# Verifies: ORK-001
def test_copyright_line_alone_is_not_a_keyword_hit() -> None:
    """Copyright lines are expected in every header and are not flagged."""
    assert lgc.check_text("Demo.java", GRANT + "// Copyright 2026 Someone Else\n" + BODY) == []


# Verifies: ORK-001
@pytest.mark.parametrize(
    "text",
    [
        ASF + BODY,
        GRANT + "/** This class is heavily based on a Hipparchus class. */\n" + BODY,
        GRANT + "/** A Modified Version Of a method from Hipparchus. */\n" + BODY,
    ],
)
def test_hipparchus_based_file_is_flagged(text: str) -> None:
    """Check 3 flags the ASF header and files that say they are based on Hipparchus code."""
    assert checks(lgc.check_text("Demo.java", text)) == ["hipparchus"]


# Verifies: ORK-001
def test_based_on_without_hipparchus_is_not_flagged() -> None:
    """A "based on" sentence is a check-3 hit only in a file that names Hipparchus."""
    text = GRANT + "/** Based on the algorithm of a published paper. */\n" + BODY
    assert lgc.check_text("Demo.java", text) == []


# Verifies: ORK-001
def test_calls_into_hipparchus_alone_are_not_flagged() -> None:
    """A file that only uses Hipparchus, with no "based on" statement, is not flagged."""
    text = GRANT + BODY.replace("{\n}", "{\n  // calls a Hipparchus solver\n}")
    assert lgc.check_text("Demo.java", text) == []


def make_tree(root: Path) -> None:
    """Three fixture files under src/main/java: clean, keyword hit, no grant."""
    base = "src/main/java/org/example/"
    write(root, base + "Clean.java", GRANT + BODY)
    write(root, base + "Mit.java", GRANT + "// MIT License\n" + BODY)
    write(root, base + "NoGrant.java", BODY)
    write(root, "src/test/java/org/example/Ignored.java", BODY)


# Verifies: ORK-001
def test_default_scope_is_src_main_java(tmp_path: Path) -> None:
    """Without a file list every main Java file is checked, and test sources are not."""
    make_tree(tmp_path)
    paths = lgc.default_paths(tmp_path)
    assert [p.rsplit("/", 1)[1] for p in paths] == ["Clean.java", "Mit.java", "NoGrant.java"]
    findings = lgc.check_files(tmp_path, paths)
    assert [(f.path.rsplit("/", 1)[1], f.check) for f in findings] == [
        ("Mit.java", "keywords"),
        ("NoGrant.java", "grant"),
    ]


# Verifies: ORK-001
def test_cli_fails_until_every_finding_is_decided(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Exit 1 with undecided findings; exit 0 once each is cleared or listed."""
    orekit = tmp_path / "orekit"
    make_tree(orekit)
    root = ["--orekit-root", str(orekit)]
    assert lgc.main(root) == 1
    assert capsys.readouterr().out.count("UNDECIDED") == 2

    decisions = tmp_path / "decisions.toml"
    decisions.write_text(
        '[[decision]]\npath = "src/main/java/org/example/Mit.java"\ncheck = "keywords"\n'
        'outcome = "listed"\nreason = "MIT block; SPDX Apache-2.0 AND MIT"\n'
        '[[decision]]\npath = "src/main/java/org/example/NoGrant.java"\ncheck = "grant"\n'
        'outcome = "listed"\nreason = "no grant; not ported"\n',
        encoding="utf-8",
    )
    assert lgc.main([*root, "--decisions", str(decisions)]) == 0
    assert "2 listed for PORTING.md" in capsys.readouterr().out


# Verifies: ORK-001
def test_file_list_limits_the_check(tmp_path: Path) -> None:
    """A PR's file list checks only those files; a missing file is a finding."""
    make_tree(tmp_path)
    listing = tmp_path / "files.txt"
    listing.write_text(
        "# files this PR ports\nsrc/main/java/org/example/Clean.java\n\n", encoding="utf-8"
    )
    assert lgc.main(["--orekit-root", str(tmp_path), "--files", str(listing)]) == 0
    listing.write_text("src/main/java/org/example/Gone.java\n", encoding="utf-8")
    assert lgc.main(["--orekit-root", str(tmp_path), "--files", str(listing)]) == 1


# Verifies: ORK-001
@pytest.mark.parametrize(
    ("entry", "message"),
    [
        ('check = "grant"\noutcome = "cleared"\nreason = "x"', "cannot be cleared"),
        ('check = "keywords"\noutcome = "cleared"', "needs a `reason`"),
        ('check = "other"\noutcome = "cleared"\nreason = "x"', "`check` must be"),
        ('check = "keywords"\noutcome = "ignored"\nreason = "x"', "`outcome` must be"),
    ],
)
def test_bad_decisions_are_errors(tmp_path: Path, entry: str, message: str) -> None:
    """A malformed decision is reported and never clears a finding."""
    decisions = tmp_path / "d.toml"
    decisions.write_text(f'[[decision]]\npath = "A.java"\n{entry}\n', encoding="utf-8")
    loaded, errors = lgc.load_decisions(decisions)
    assert loaded == {}
    assert len(errors) == 1
    assert message in errors[0]


# Verifies: ORK-001
def test_stale_decision_is_an_error(tmp_path: Path) -> None:
    """A decision for a file the check no longer flags fails the run, so records stay current."""
    make_tree(tmp_path)
    decisions = tmp_path / "d.toml"
    decisions.write_text(
        '[[decision]]\npath = "src/main/java/org/example/Clean.java"\ncheck = "keywords"\n'
        'outcome = "cleared"\nreason = "stale"\n',
        encoding="utf-8",
    )
    listing = tmp_path / "files.txt"
    listing.write_text("src/main/java/org/example/Clean.java\n", encoding="utf-8")
    argv = ["--orekit-root", str(tmp_path), "--files", str(listing), "--decisions", str(decisions)]
    assert lgc.main(argv) == 1


# Verifies: ORK-001
def test_missing_listed_file_has_its_own_check_that_cannot_be_decided(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """A listed path that is not a file is a `missing` finding; no decision can pass it."""
    make_tree(tmp_path)
    listing = tmp_path / "files.txt"
    listing.write_text("src/main/java/org/example/Gone.java\n", encoding="utf-8")
    argv = ["--orekit-root", str(tmp_path), "--files", str(listing)]
    assert lgc.main(argv) == 1
    assert "[missing]" in capsys.readouterr().out
    for check in ("grant", "missing"):
        decisions = tmp_path / "d.toml"
        decisions.write_text(
            f'[[decision]]\npath = "src/main/java/org/example/Gone.java"\ncheck = "{check}"\n'
            'outcome = "listed"\nreason = "x"\n',
            encoding="utf-8",
        )
        assert lgc.main([*argv, "--decisions", str(decisions)]) == 1
        out = capsys.readouterr().out
        assert "listed:" not in out
        assert "UNDECIDED: src/main/java/org/example/Gone.java: [missing]" in out


# Verifies: ORK-001
@pytest.mark.parametrize("kind", ["under-a-file", "directory"])
def test_listed_path_that_is_not_a_regular_file_is_missing(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], kind: str
) -> None:
    """A path under a regular file, or a directory, is one `missing` finding, not an error."""
    make_tree(tmp_path)
    if kind == "under-a-file":
        rel = "src/main/java/org/example/Clean.java/x"
    else:
        rel = "src/main/java/org/example/d.java"
        (tmp_path / rel).mkdir()
    assert lgc.check_files(tmp_path, [rel]) == [
        lgc.Finding(rel, lgc.MISSING, "file not found under the Orekit root")
    ]
    listing = tmp_path / "files.txt"
    listing.write_text(rel + "\n", encoding="utf-8")
    assert lgc.main(["--orekit-root", str(tmp_path), "--files", str(listing)]) == 1
    captured = capsys.readouterr()
    assert f"{rel}: [missing]" in captured.out
    assert captured.err == ""


def outside_paths(tmp_path: Path) -> list[str]:
    """Build an Orekit root and three listed paths that each reach a clean file outside it."""
    root = tmp_path / "orekit"
    make_tree(root)
    outside = tmp_path / "Outside.java"
    outside.write_text(GRANT + BODY, encoding="utf-8")
    (root / "link.java").symlink_to(outside)
    return [str(outside), "../Outside.java", "link.java"]


# Verifies: ORK-001
@pytest.mark.parametrize("which", [0, 1, 2], ids=["absolute", "dotdot", "symlink"])
def test_paths_outside_the_root_exit_2(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], which: int
) -> None:
    """A listed path that leaves the root is an input error, never read or reported as clean."""
    entry = outside_paths(tmp_path)[which]
    listing = tmp_path / "files.txt"
    listing.write_text(entry + "\n", encoding="utf-8")
    assert lgc.main(["--orekit-root", str(tmp_path / "orekit"), "--files", str(listing)]) == 2
    captured = capsys.readouterr()
    assert "ERROR:" in captured.err
    assert "leaves the Orekit root" in captured.err
    assert "1 files" not in captured.out


# Verifies: ORK-001
@pytest.mark.parametrize(
    ("kind", "message"),
    [
        ("no-decisions", "cannot read the decisions file"),
        ("bad-toml", "invalid TOML"),
        ("no-file-list", "cannot read the file list"),
        ("binary-file-list", "cannot read the file list"),
    ],
)
def test_unreadable_inputs_are_reported_cleanly(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], kind: str, message: str
) -> None:
    """IO and TOML errors print one `ERROR:` line and exit 2, without a traceback."""
    orekit = tmp_path / "orekit"
    make_tree(orekit)
    argv = ["--orekit-root", str(orekit)]
    if kind == "no-decisions":
        argv += ["--decisions", str(tmp_path / "absent.toml")]
    elif kind == "bad-toml":
        bad = tmp_path / "bad.toml"
        bad.write_text("[[decision]\npath = \n", encoding="utf-8")
        argv += ["--decisions", str(bad)]
    elif kind == "no-file-list":
        argv += ["--files", str(tmp_path / "absent.txt")]
    else:
        listing = tmp_path / "files.txt"
        listing.write_bytes(b"src/main/java/\xff.java\n")
        argv += ["--files", str(listing)]
    assert lgc.main(argv) == 2
    err = capsys.readouterr().err
    assert err.startswith("ERROR: ")
    assert message in err
    assert "Traceback" not in err


# Verifies: ORK-001
def test_duplicate_decision_is_an_error(tmp_path: Path) -> None:
    """Two decisions for one (path, check) are an error; the first one is kept."""
    decisions = tmp_path / "d.toml"
    entry = '[[decision]]\npath = "A.java"\ncheck = "keywords"\noutcome = "{}"\nreason = "{}"\n'
    decisions.write_text(
        entry.format("cleared", "first") + entry.format("listed", "second"), encoding="utf-8"
    )
    loaded, errors = lgc.load_decisions(decisions)
    assert loaded == {("A.java", "keywords"): lgc.Decision("cleared", "first")}
    assert len(errors) == 1
    assert "duplicate decision for A.java (keywords)" in errors[0]


# Verifies: ORK-001
def test_non_utf8_bytes_are_kept_like_grep(tmp_path: Path) -> None:
    """A non-UTF-8 byte stays in the text, as `grep` keeps it on raw bytes.

    A byte inside the grant phrase breaks the phrase, so the grant is flagged (dropping the byte
    would join the phrase into a false grant), and the file is read without a decoding error.
    """
    rel = "src/main/java/org/example/Latin.java"
    raw = (GRANT + BODY).encode("utf-8").replace(b"Version 2.0", b"Version\xff 2.0")
    path = tmp_path / rel
    path.parent.mkdir(parents=True)
    path.write_bytes(raw)
    assert checks(lgc.check_files(tmp_path, [rel])) == ["grant"]
    clean = tmp_path / "src/main/java/org/example/Clean.java"
    clean.write_bytes((GRANT + "// caf\xe9\n" + BODY).encode("latin-1"))
    assert lgc.check_files(tmp_path, ["src/main/java/org/example/Clean.java"]) == []


def run_listing(tmp_path: Path, root: Path, entry: str) -> int:
    """Run the CLI on ``root`` with a file list holding the one line ``entry``."""
    listing = tmp_path / "files.txt"
    listing.write_text(entry + "\n", encoding="utf-8")
    return lgc.main(["--orekit-root", str(root), "--files", str(listing)])


# Verifies: ORK-001
@pytest.mark.parametrize("kind", ["symlink-loop", "nul-byte"])
def test_unresolvable_listed_path_exits_2(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], kind: str
) -> None:
    """A symlink loop or a NUL byte in a listed path is an input error, not a traceback."""
    orekit = tmp_path / "orekit"
    make_tree(orekit)
    if kind == "symlink-loop":
        (orekit / "loop1.java").symlink_to("loop2.java")
        (orekit / "loop2.java").symlink_to("loop1.java")
        entry = "loop1.java"
    else:
        entry = "src/main/java/org/example/Cl\0ean.java"
    assert run_listing(tmp_path, orekit, entry) == 2
    captured = capsys.readouterr()
    assert captured.err.startswith("ERROR: ")
    assert "Traceback" not in captured.err
    assert "files," not in captured.out


# Verifies: ORK-001
@pytest.mark.parametrize("kind", ["relative", "symlinked"])
def test_root_is_resolved_before_the_containment_check(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, kind: str
) -> None:
    """A relative or symlinked Orekit root still accepts the files under it."""
    orekit = tmp_path / "orekit"
    make_tree(orekit)
    if kind == "relative":
        monkeypatch.chdir(tmp_path)
        root = Path("orekit")
    else:
        root = tmp_path / "orekit-link"
        root.symlink_to(orekit, target_is_directory=True)
    assert run_listing(tmp_path, root, "src/main/java/org/example/Clean.java") == 0


# Verifies: ORK-001
@pytest.mark.skipif(
    not hasattr(os, "geteuid") or os.geteuid() == 0, reason="root reads a mode-000 file"
)
def test_unreadable_listed_java_file_exits_2(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """A listed Java file that cannot be read prints one `ERROR:` line and exits 2."""
    orekit = tmp_path / "orekit"
    make_tree(orekit)
    rel = "src/main/java/org/example/Clean.java"
    (orekit / rel).chmod(0)
    try:
        assert run_listing(tmp_path, orekit, rel) == 2
    finally:
        (orekit / rel).chmod(0o644)
    captured = capsys.readouterr()
    assert captured.err == f"ERROR: {rel}: cannot read: Permission denied\n"
    assert "files," not in captured.out
