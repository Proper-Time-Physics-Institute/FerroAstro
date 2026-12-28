# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Tests for tools/governance.py: the hold rule, maintainer labels and approvals (ADR-0015)."""

from __future__ import annotations

import re
import tomllib
from pathlib import Path
from typing import Any

import pytest

import governance as gov

ROOT = Path(__file__).resolve().parents[2]
M = frozenset({"alice", "bob"})


def ev(kind: str, label: str, actor: str) -> dict[str, object]:
    return {"event": kind, "label": {"name": label}, "actor": {"login": actor}}


# Verifies: ORG-009
def test_hold_label_present_holds_whoever_set_it() -> None:
    assert gov.hold_active([ev("labeled", "hold", "agent")], ["hold"], M)
    assert not gov.hold_active([], [], M)


# Verifies: ORG-009
def test_only_a_maintainer_can_clear_a_hold() -> None:
    events = [ev("labeled", "hold", "alice"), ev("unlabeled", "hold", "agent")]
    assert gov.hold_active(events, [], M)
    events.append(ev("unlabeled", "hold", "Bob"))
    assert not gov.hold_active(events, [], M)


# Verifies: ORG-009
def test_a_non_maintainer_hold_also_needs_a_maintainer_to_clear() -> None:
    events = [ev("labeled", "hold", "agent"), ev("unlabeled", "hold", "agent")]
    assert gov.hold_active(events, [], M)
    events += [ev("labeled", "hold", "alice"), ev("unlabeled", "hold", "alice")]
    assert not gov.hold_active(events, [], M)
    events.append(ev("labeled", "hold", "agent"))
    assert gov.hold_active(events, ["hold"], M)
    assert gov.hold_active(events, [], M)


# Verifies: TST-004
def test_golden_change_counts_only_when_a_maintainer_applied_it() -> None:
    lab = "golden-change"
    assert gov.maintainer_label([ev("labeled", lab, "alice")], [lab], lab, M)
    assert not gov.maintainer_label([ev("labeled", lab, "agent")], [lab], lab, M)
    assert not gov.maintainer_label([ev("labeled", lab, "alice")], [], lab, M)
    relabeled = [ev("labeled", lab, "alice"), ev("unlabeled", lab, "x"), ev("labeled", lab, "x")]
    assert not gov.maintainer_label(relabeled, [lab], lab, M)


# Verifies: TST-004
def test_golden_change_is_bound_to_the_head() -> None:
    lab = "golden-change"

    def at(kind: str, actor: str, when: str) -> dict[str, object]:
        return {**ev(kind, lab, actor), "created_at": when}

    head = "2026-12-18T10:00:00Z"
    assert gov.maintainer_label(
        [at("labeled", "alice", "2026-12-18T10:05:00Z")], [lab], lab, M, head
    )
    assert gov.maintainer_label([at("labeled", "alice", head)], [lab], lab, M, head)
    # Applied before the current head arrived (a later push): does not count.
    assert not gov.maintainer_label(
        [at("labeled", "alice", "2026-12-18T09:59:59Z")], [lab], lab, M, head
    )
    # No timestamp on the event: fails closed.
    assert not gov.maintainer_label([ev("labeled", lab, "alice")], [lab], lab, M, head)
    # Re-applied after the push: counts again.
    again = [
        at("labeled", "alice", "2026-12-18T09:00:00Z"),
        at("unlabeled", "alice", "2026-12-18T10:01:00Z"),
        at("labeled", "bob", "2026-12-18T10:02:00Z"),
    ]
    assert gov.maintainer_label(again, [lab], lab, M, head)


# Verifies: TST-004
def test_head_arrival_is_the_earliest_check_suite_on_the_head_branch() -> None:
    def suite(when: str, branch: str) -> dict[str, object]:
        return {"created_at": when, "head_branch": branch}

    suites = [
        suite("2026-12-18T10:03:00Z", "feat/x"),
        suite("2026-12-18T10:00:00Z", "feat/x"),
        suite("2026-12-17T08:00:00Z", "other"),
        {},
    ]
    assert gov.head_arrived_at(suites, "feat/x") == "2026-12-18T10:00:00Z"
    # No suite on the head branch, or none with a timestamp: no arrival time (fails closed).
    assert gov.head_arrived_at(suites, "missing") is None
    assert gov.head_arrived_at([], "feat/x") is None
    assert gov.head_arrived_at([{"head_branch": "feat/x"}], "feat/x") is None


class _StubGitHub(gov.GitHub):
    """``GitHub`` with ``get`` answered from memory, so ``get_all`` paging runs for real."""

    def __init__(self, pr: Any, events: list[Any], suite_pages: list[list[Any]]) -> None:
        super().__init__("o/r", "no-token")
        self.pr, self.events, self.suite_pages = pr, events, suite_pages

    def get(self, path: str) -> Any:
        base, _, query = path.partition("?")
        page = int(dict(q.split("=") for q in query.split("&"))["page"]) if query else 1
        if base == "pulls/7":
            return self.pr
        if base == "issues/7/events":
            return self.events if page == 1 else []
        if base == "pulls/7/reviews":
            return []
        assert base == "commits/h2/check-suites", path
        suites = self.suite_pages[page - 1] if page <= len(self.suite_pages) else []
        return {"total_count": sum(map(len, self.suite_pages)), "check_suites": suites}


def _flags(
    monkeypatch: pytest.MonkeyPatch, out_dir: Path, label_at: str, suite_pages: list[list[Any]]
) -> dict[str, str]:
    """Run ``cmd_flags`` on PR 7 (head ``h2`` on ``feat/x``, labelled by alice at ``label_at``)."""
    lab = "golden-change"
    pr = {"labels": [{"name": lab}], "head": {"sha": "h2", "ref": "feat/x"}}
    events = [{**ev("labeled", lab, "alice"), "created_at": label_at}]
    stub = _StubGitHub(pr, events, suite_pages)
    monkeypatch.setattr(gov, "_context", lambda: (stub, 7))
    out_dir.mkdir()
    out = out_dir / "github_output"
    monkeypatch.setenv("GITHUB_OUTPUT", str(out))
    assert gov.cmd_flags(M) == 0
    return dict(line.split("=", 1) for line in out.read_text(encoding="utf-8").splitlines())


# Verifies: TST-004
def test_cmd_flags_binds_golden_change_to_the_head(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    def suite(when: str, branch: str = "feat/x") -> dict[str, object]:
        return {"created_at": when, "head_branch": branch}

    label = "2026-12-18T10:05:00Z"
    # No check suite for the head: the maintainer label does not count (fail closed).
    assert _flags(monkeypatch, tmp_path / "a", label, [])["golden_change"] == "false"
    # Label applied before the earliest head-branch suite (a later push): stale.
    stale = [[suite("2026-12-18T10:09:00Z"), suite("2026-12-18T10:06:00Z")]]
    assert _flags(monkeypatch, tmp_path / "b", label, stale)["golden_change"] == "false"
    # Label applied after it: counts.
    fresh = [[suite("2026-12-18T10:09:00Z"), suite("2026-12-18T10:00:00Z")]]
    assert _flags(monkeypatch, tmp_path / "c", label, fresh)["golden_change"] == "true"
    # A suite on another branch only gives no arrival time: fails closed.
    other = [[suite("2026-12-18T10:00:00Z", "other")]]
    assert _flags(monkeypatch, tmp_path / "d", label, other)["golden_change"] == "false"
    # The earliest suite is on page 2: every page of check suites is read.
    paged = [[suite("2026-12-18T10:09:00Z")] * 100, [suite("2026-12-18T10:00:00Z")]]
    assert _flags(monkeypatch, tmp_path / "e", label, paged)["golden_change"] == "true"


# Verifies: TST-006
def test_approval_must_be_a_maintainer_on_the_current_head() -> None:
    def review(user: str, state: str, sha: str) -> dict[str, object]:
        return {"user": {"login": user}, "state": state, "commit_id": sha}

    assert gov.maintainer_approved([review("alice", "APPROVED", "h2")], "h2", M)
    assert not gov.maintainer_approved([review("alice", "APPROVED", "h1")], "h2", M)
    assert not gov.maintainer_approved([review("agent", "APPROVED", "h2")], "h2", M)
    later = [review("alice", "APPROVED", "h2"), review("alice", "CHANGES_REQUESTED", "h2")]
    assert not gov.maintainer_approved(later, "h2", M)
    commented = [review("alice", "APPROVED", "h2"), review("alice", "COMMENTED", "h2")]
    assert gov.maintainer_approved(commented, "h2", M)


# Verifies: ORG-009
def test_pr_number_from_events() -> None:
    assert gov.pr_number("pull_request", {"pull_request": {"number": 7}}) == 7
    queue = {"merge_group": {"head_ref": "refs/heads/gh-readonly-queue/main/pr-46-abc123"}}
    assert gov.pr_number("merge_group", queue) == 46
    with pytest.raises(ValueError, match="merge-queue ref"):
        gov.pr_number("merge_group", {"merge_group": {"head_ref": "refs/heads/main"}})


# Verifies: ORG-011
def test_codeowners_match_the_maintainer_list() -> None:
    # GitHub CODEOWNERS cannot name a GitHub App, so App logins (``…[bot]``) in the maintainer
    # list are exempt from the match; every human maintainer must still own every pattern.
    listed = gov.load_maintainers(ROOT / ".github" / "governance" / "maintainers.txt")
    # Exactly one App may be listed (founder decision 2026-12-13, ADR-0015 amendment); any other
    # "[bot]" entry fails here instead of passing silently.
    assert {m for m in listed if m.endswith("[bot]")} <= {"ptpi-reviewer[bot]"}
    maintainers = frozenset(m for m in listed if not m.endswith("[bot]"))
    assert maintainers
    owners: set[str] = set()
    ownerless: list[str] = []
    for raw in (ROOT / ".github" / "CODEOWNERS").read_text(encoding="utf-8").splitlines():
        line = raw.split("#", 1)[0].split()
        if line and len(line) == 1:
            ownerless.append(line[0])
        elif line:
            assert not ownerless, f"owned pattern after the owner-less ones: {raw}"
            assert {o.lstrip("@").casefold() for o in line[1:]} == maintainers, raw
            owners.update(line[1:])
    assert {o.lstrip("@").casefold() for o in owners} == maintainers
    # Only the paths delegated to the ratchet (founder decision 2026-12-26) may be owner-less, and
    # they must come last so they override `/ci/` (GitHub uses the last matching pattern).
    assert ownerless == list(OWNERLESS), ownerless


OWNERLESS = ("/ci/corpus/", "/ci/**/README.md")


def _approval_paths() -> list[str]:
    """The ``approval_paths`` list of ci/ratchet.toml, parsed."""
    with (ROOT / "ci" / "ratchet.toml").open("rb") as fh:
        paths = tomllib.load(fh)["approval_paths"]
    assert isinstance(paths, list)
    return [str(p) for p in paths]


# Verifies: ORG-011
def test_data_pins_left_codeowners_for_the_ratchet() -> None:
    patterns = [
        raw.split()[0]
        for raw in (ROOT / ".github" / "CODEOWNERS").read_text(encoding="utf-8").splitlines()
        if raw.split("#", 1)[0].strip()
    ]
    assert "/tests/data/MANIFEST.toml" not in patterns
    assert "/ci/" in patterns
    assert "/.github/" in patterns
    assert _approval_paths()[:3] == [
        "tests/data/MANIFEST.toml",
        "ci/corpus/**/*",
        "ci/**/README.md",
    ]


# Founder decision 2026-12-27, "Move ADRs + vectors (Recommended)": these left CODEOWNERS for the
# ratchet's approval_paths.
MOVED_2026_12_27 = ("/docs/adr/", "/tests/vectors/", "/crates/ferroastro-vectors/")


def _codeowners() -> list[tuple[str, tuple[str, ...]]]:
    """Return each CODEOWNERS pattern with its owners, in file order."""
    rows = []
    for raw in (ROOT / ".github" / "CODEOWNERS").read_text(encoding="utf-8").splitlines():
        line = raw.split("#", 1)[0].split()
        if line:
            rows.append((line[0], tuple(line[1:])))
    return rows


def _owners_of(path: str) -> tuple[str, ...]:
    """Owners GitHub would assign to the repository-relative file ``path`` (last match wins).

    Enough of the CODEOWNERS syntax for this file: an anchored directory (``/d/``), an anchored file
    or ``*`` glob, ``/d/**/name`` and an unanchored bare name (``AGENTS.md``).
    """
    owners: tuple[str, ...] = ()
    for pattern, who in _codeowners():
        if pattern.startswith("/"):
            pat = pattern[1:]
            if pat.endswith("/"):
                hit = path.startswith(pat)
            else:
                rx = re.escape(pat).replace(r"\*\*/", "(?:.*/)?").replace(r"\*", "[^/]*")
                hit = re.fullmatch(rx, path) is not None
        else:
            hit = path.rsplit("/", 1)[-1] == pattern
        if hit:
            owners = who
    return owners


# Verifies: ORG-011
def test_adrs_and_vectors_left_codeowners_for_the_ratchet() -> None:
    patterns = [p for p, _ in _codeowners()]
    for moved in MOVED_2026_12_27:
        assert moved not in patterns, moved
    for path in (
        "docs/adr/0015-evidence-gated-merges.md",
        "docs/adr/README.md",
        "tests/vectors/ephem.toml",
        "tests/vectors/schema.json",
        "crates/ferroastro-vectors/src/lib.rs",
        "crates/ferroastro-vectors/Cargo.toml",
    ):
        assert _owners_of(path) == (), path
    # Everything else named in the decision stays human-owned.
    humans = ("@temoTxt", "@Zorns-Lemmon")
    for path in (
        "tools/trace.py",
        "tools/ratchet.py",
        "tools/governance.py",
        "tools/lint_workflows.py",
        "tools/tests/test_ratchet.py",
        ".github/CODEOWNERS",
        ".github/governance/maintainers.txt",
        ".github/workflows/ratchet.yml",
        "ci/ratchet.toml",
        "ci/oracles/orekit14/Dockerfile",
        "ci/scenarios/s.toml",
        "ci/golden/erfa/x.csv",
        "tests/goldens/x.csv",
        "AGENTS.md",
    ):
        assert _owners_of(path) == humans, path
    assert _approval_paths() == [
        "tests/data/MANIFEST.toml",
        "ci/corpus/**/*",
        "ci/**/README.md",
        "docs/adr/**/*",
        "tests/vectors/**/*",
        "crates/ferroastro-vectors/**/*",
        ".gitattributes",
        "**/.gitattributes",
    ]


# Verifies: ORG-011, TST-006
def test_moved_paths_are_cleared_only_by_a_maintainer_approval_of_the_head() -> None:
    # The real base-tree list: ptpi-reviewer[bot] is a maintainer, an unlisted login is not.
    listed = gov.load_maintainers(ROOT / ".github" / "governance" / "maintainers.txt")
    assert "ptpi-reviewer[bot]" in listed
    assert "temotxt" in listed
    assert "ptpi-builder[bot]" not in listed

    def review(user: str, sha: str) -> dict[str, object]:
        return {"user": {"login": user}, "state": "APPROVED", "commit_id": sha}

    assert gov.maintainer_approved([review("ptpi-reviewer[bot]", "h2")], "h2", listed)
    assert gov.maintainer_approved([review("temoTxt", "h2")], "h2", listed)
    # Stale head: an approval of an earlier push does not count.
    assert not gov.maintainer_approved([review("ptpi-reviewer[bot]", "h1")], "h2", listed)
    # Not on maintainers.txt.
    assert not gov.maintainer_approved([review("ptpi-builder[bot]", "h2")], "h2", listed)


# Verifies: ORG-011
def test_codeowners_cover_the_org011_surface() -> None:
    patterns = {
        raw.split()[0]
        for raw in (ROOT / ".github" / "CODEOWNERS").read_text(encoding="utf-8").splitlines()
        if raw.split("#", 1)[0].strip()
    }
    required = {
        "/ci/", "/.github/", "/tools/trace.py", "/tools/lint_*.py",
        "/deny.toml", "/rust-toolchain.toml", "/REUSE.toml", "/LICENSE*", "/LICENSES/",
        "/NOTICE", "/CONTRIBUTING.md", "AGENTS.md", "/CLAUDE.md", "/tests/goldens/",
        "/tools/ratchet.py", "/tools/governance.py", "/tools/verify_signatures.py",
    }  # fmt: skip
    assert required <= patterns, required - patterns
    org = (ROOT / "docs" / "requirements" / "ORG.md").read_text(encoding="utf-8")
    block = re.search(r"id: ORG-011\n.*?```", org, re.DOTALL)
    assert block is not None
    for pattern in patterns:
        assert pattern.strip("/") in block.group(0), f"{pattern} missing from ORG-011"
