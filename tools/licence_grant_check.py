# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
r"""Mechanical licence-grant check for Orekit files a port PR takes (ADR-0021 §8, ORK-001).

The three checks are those of ADR-0021 §8, in Python so that a port PR can run them on the files
it ports and record what the hand reading decided:

1. ``grant``: the header before the first ``package`` line, joined into one line, carries the
   Apache-2.0 grant (the phrase "under the Apache License, Version 2.0" followed by the
   ``www.apache.org/licenses/LICENSE-2.0`` URL). A file without it is a finding.
2. ``keywords``: licence or permission text other than the grant anywhere in the file (MIT, BSD,
   GNU/GPL, permission and redistribution clauses, "software licence", "all rights reserved",
   Creative Commons, ``LicenseRef``). Copyright lines are not flagged.
3. ``hipparchus``: the Apache Software Foundation header, or a file that names Hipparchus and says
   it is "based on" or a "modified version of" something.

Every finding must be read by hand. A decisions file (TOML) records the outcome per file and
check: ``cleared`` with the reason, or ``listed`` (the file goes into the crate's PORTING.md with
its terms and is not ported until the ADR-0021 §8 rule for it is applied). A ``grant`` finding
can only be ``listed``. The check exits 0 when every finding has a decision, and 1 otherwise.

The script only reads a clone of Orekit that lives outside every repository (ADR-0021 §2); it
copies nothing from it. Usage, from ``tools/``::

    uv run python licence_grant_check.py --orekit-root ~/ref/orekit-14.0
    uv run python licence_grant_check.py --orekit-root ~/ref/orekit-14.0 \
        --files port-files.txt --decisions decisions.toml

Without ``--files`` every ``*.java`` file under ``src/main/java`` is checked. ``--files`` names a
text file with one path per line, relative to the Orekit root (blank lines and ``#`` comments are
skipped). The decisions file has one table per decision::

    [[decision]]
    path = "src/main/java/org/orekit/example/Example.java"
    check = "keywords"
    outcome = "cleared"
    reason = "the only hit says the code it is based on is under the Apache Software License V2"
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from collections.abc import Iterable, Sequence
from dataclasses import dataclass
from pathlib import Path

CHECKS = ("grant", "keywords", "hipparchus")
OUTCOMES = ("cleared", "listed")

# Check 1: the grant phrase, then the URL, in the header joined into one line.
GRANT_RE = re.compile(
    r"under the Apache License, Version 2\.0.*www\.apache\.org/licenses/LICENSE-2\.0"
)
# Check 2: licence or permission text other than the grant (the ADR-0021 §8 `grep -E` pattern).
KEYWORD_RE = re.compile(
    r"MIT License|BSD|GNU|GPL|Permission is hereby granted|Redistribution and use"
    r"|[Ss]oftware [Ll]icen[cs]e|All [Rr]ights [Rr]eserved|Creative Commons|CC[- ]BY|LicenseRef"
)
# Check 3: the ASF header, or a file naming Hipparchus that says it is based on other code.
ASF_HEADER = "Licensed to the Apache Software Foundation"
BASED_ON_RE = re.compile(r"based on|modified version of", re.IGNORECASE)


@dataclass(frozen=True, order=True)
class Finding:
    """One check that flagged one file; ``path`` is relative to the Orekit root."""

    path: str
    check: str
    detail: str


@dataclass(frozen=True)
class Decision:
    """The hand reading of one finding."""

    outcome: str
    reason: str


def header_before_package(text: str) -> str:
    r"""Return the lines up to and including the first ``package`` line, joined by spaces.

    This is ``sed "/^package /q" | tr "\n" " "`` of ADR-0021 §8: a file without a ``package``
    line yields the whole file.
    """
    out: list[str] = []
    for line in text.split("\n"):
        out.append(line)
        if line.startswith("package "):
            break
    return " ".join(out)


def check_text(path: str, text: str) -> list[Finding]:
    """Run the three checks on one file's text and return its findings."""
    findings: list[Finding] = []
    if not GRANT_RE.search(header_before_package(text)):
        detail = "no Apache-2.0 grant in the header before `package`"
        findings.append(Finding(path, "grant", detail))
    hits = sorted({m.group(0) for m in KEYWORD_RE.finditer(text)})
    if hits:
        findings.append(Finding(path, "keywords", "matched " + ", ".join(repr(h) for h in hits)))
    if ASF_HEADER in text:
        findings.append(Finding(path, "hipparchus", "Apache Software Foundation header"))
    elif "Hipparchus" in text and BASED_ON_RE.search(text):
        detail = "names Hipparchus and says it is based on code"
        findings.append(Finding(path, "hipparchus", detail))
    return findings


def check_files(root: Path, paths: Iterable[str]) -> list[Finding]:
    """Check each file (relative to ``root``); a missing file is a ``grant`` finding."""
    findings: list[Finding] = []
    for rel in paths:
        file = root / rel
        if not file.is_file():
            findings.append(Finding(rel, "grant", "file not found under the Orekit root"))
            continue
        # Bytes that are not UTF-8 are kept as surrogates, so no header text is lost.
        text = file.read_bytes().decode("utf-8", errors="surrogateescape")
        findings += check_text(rel, text)
    return sorted(findings)


def default_paths(root: Path) -> list[str]:
    """Every ``*.java`` file under ``src/main/java``, relative to ``root``, sorted."""
    base = root / "src" / "main" / "java"
    return sorted(p.relative_to(root).as_posix() for p in base.rglob("*.java"))


def read_file_list(path: Path) -> list[str]:
    """Read one path per line; skip blank lines and ``#`` comments."""
    lines = (line.strip() for line in path.read_text(encoding="utf-8").splitlines())
    return [line for line in lines if line and not line.startswith("#")]


def load_decisions(path: Path) -> tuple[dict[tuple[str, str], Decision], list[str]]:
    """Parse a decisions file; return the decisions and any errors in it."""
    with path.open("rb") as fh:
        data = tomllib.load(fh)
    decisions: dict[tuple[str, str], Decision] = {}
    errors: list[str] = []
    entries = data.get("decision", [])
    if not isinstance(entries, list):
        return {}, [f"{path}: `decision` must be an array of tables"]
    for n, entry in enumerate(entries, 1):
        where = f"{path} decision {n}"
        if not isinstance(entry, dict):
            errors.append(f"{where}: not a table")
            continue
        rel, check, outcome = entry.get("path"), entry.get("check"), entry.get("outcome")
        reason = entry.get("reason")
        if not isinstance(rel, str) or not rel:
            errors.append(f"{where}: missing `path`")
            continue
        if check not in CHECKS:
            errors.append(f"{where}: `check` must be one of {CHECKS}, got {check!r}")
            continue
        if outcome not in OUTCOMES:
            errors.append(f"{where}: `outcome` must be one of {OUTCOMES}, got {outcome!r}")
            continue
        if not isinstance(reason, str) or not reason.strip():
            errors.append(f"{where}: every decision needs a `reason`")
            continue
        if check == "grant" and outcome == "cleared":
            errors.append(f"{where}: a missing grant cannot be cleared, only `listed`")
            continue
        if (rel, check) in decisions:
            errors.append(f"{where}: duplicate decision for {rel} ({check})")
            continue
        decisions[(rel, str(check))] = Decision(str(outcome), reason.strip())
    return decisions, errors


def undecided(findings: Sequence[Finding], decisions: dict[tuple[str, str], Decision]) -> list[str]:
    """Return one line per finding that has no decision."""
    return [
        f"{f.path}: [{f.check}] {f.detail}" for f in findings if (f.path, f.check) not in decisions
    ]


def main(argv: Sequence[str] | None = None) -> int:
    """Run the check; exit 0 only when every finding has a decision."""
    parser = argparse.ArgumentParser(
        description="Mechanical licence-grant check for Orekit files (ADR-0021 §8, ORK-001)."
    )
    parser.add_argument("--orekit-root", type=Path, required=True, help="Orekit clone root")
    parser.add_argument("--files", type=Path, help="file listing the paths to check")
    parser.add_argument("--decisions", type=Path, help="TOML file with the hand-read outcomes")
    args = parser.parse_args(argv)

    root: Path = args.orekit_root
    if not root.is_dir():
        print(f"error: {root} is not a directory", file=sys.stderr)
        return 2
    paths = read_file_list(args.files) if args.files else default_paths(root)
    if not paths:
        print("error: no files to check", file=sys.stderr)
        return 2
    findings = check_files(root, paths)
    decisions: dict[tuple[str, str], Decision] = {}
    errors: list[str] = []
    if args.decisions:
        decisions, errors = load_decisions(args.decisions)
    flagged = {(f.path, f.check) for f in findings}
    errors += [
        f"decision for {rel} ({check}) matches no finding"
        for rel, check in sorted(decisions)
        if (rel, check) not in flagged
    ]
    for f in findings:
        decision = decisions.get((f.path, f.check))
        if decision is not None:
            print(f"{decision.outcome}: {f.path} [{f.check}] {decision.reason}")
    open_findings = undecided(findings, decisions)
    for line in open_findings:
        print(f"UNDECIDED: {line}")
    for line in errors:
        print(f"ERROR: {line}", file=sys.stderr)
    listed = sorted({p for (p, _), d in decisions.items() if d.outcome == "listed"})
    print(
        f"{len(paths)} files, {len(findings)} findings, {len(open_findings)} undecided, "
        f"{len(listed)} listed for PORTING.md"
    )
    return 1 if open_findings or errors else 0


if __name__ == "__main__":
    sys.exit(main())
