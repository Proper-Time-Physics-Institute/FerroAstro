# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Tests for the Orekit-lane licence-grant check (``licence_grant_check.py``).

The fixtures are small invented Java headers written here, not Orekit source.
"""

from __future__ import annotations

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
