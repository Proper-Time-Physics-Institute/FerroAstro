<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# ORG — Organization, governance and contribution policy

**Scope.** These requirements cover the project-level structure of FerroAstro. They include the mission document, the flagship Mercury perihelion ladder (the parent of every rung requirement), the requirements and traceability system itself, architecture decision records, milestones and labels, the software classification and tailoring statement, contributor sign-off and commit signing, and the evidence-gated merge policy with its human-owned meta surface (ORG-009, ORG-011; ADR-0015). Source: Journal #5 (`docs/strategy/journal/05-organization-standards.md`), revised by Journal #6 (`06-maintainer-decisions.md`). Journal #6 changes three things here. ORG-008 now requires a DCO sign-off instead of a CLA. The CLA moves to a new requirement, ORG-010. Traceability starts with `tools/trace.py`, and an ADR will evaluate StrictDoc and OpenFastTrace.

---

### ORG-001 — Mission document

```yaml
id: ORG-001
title: "docs/strategy/MISSION.md states goal, non-goals and flagship deliverable"
status: draft
criticality: low
verification: inspection
statement: >-
  The project SHALL maintain docs/strategy/MISSION.md stating the goal, the
  non-goals and the flagship deliverable.
acceptance: >-
  MISSION.md exists on main and contains goal, non-goals and flagship sections.
source: >-
  docs/strategy/journal/05-organization-standards.md §1 and ORG-001.
parent: null
related: [ORG-002]
notes: null
```

### ORG-002 — Flagship Mercury perihelion ladder

```yaml
id: ORG-002
title: "Flagship: Mercury perihelion precession ladder, each rung with a cited value and tolerance"
status: draft
criticality: high
verification: test
statement: >-
  The flagship SHALL be the Mercury perihelion precession ladder. Newtonian
  rungs: two-body (zero precession), then planets, then Moon/asteroids, then
  solar J2, then DE440-equivalent physics. Relativistic rungs: SR in two
  formulations with caveats, then the Schwarzschild test particle, then 1PN
  Sun-only, then full EIH N-body with PPN β, γ free. Each rung SHALL have an
  acceptance test with a cited reference value and a stated tolerance. Each
  rung SHALL both reproduce the published value and carry an independent
  error budget, with a numerical secular fit checked against the analytic
  formula where one exists.
acceptance: >-
  Every rung has at least one PHY- child requirement with a cited value and
  tolerance, and each such child is verified by a test (TRACE.md shows no
  uncovered PHY- requirement).
source: >-
  docs/strategy/journal/00-kickoff.md Decisions;
  docs/strategy/journal/05-organization-standards.md ORG-002 and lead review
  notes (rung expansion; answer to open question 6 = both).
parent: null
related: [ORG-001, ORG-006]
notes: >-
  Journal #5's ORG-002 text lists only four rungs (two-body, planetary, 1PN GR,
  ephemeris comparison). Its lead review says the roadmap expands them to the
  kickoff ladder, which is used here. DE440 reproduction is a separate
  milestone; fitting to observations is a later stage (kickoff).
  MOVED TO M6 (maintainer decision of 2026-11-22, decision record: issue
  #70, taken after the milestone audit of main at e86984d):
  this requirement leaves M0's key list in
  docs/strategy/ROADMAP.md and joins M6's. Its acceptance is a whole-ladder
  property (every PHY rung requirement verified, none uncovered in TRACE.md),
  and the last rungs to land are M6's (PHY-016, and PHY-017, which waits on
  OI-01 and OI-02). Status unchanged (draft).
```

### ORG-003 — Stable requirement IDs in YAML blocks

```yaml
id: ORG-003
title: "Requirements have stable prefixed IDs in YAML blocks with status, criticality, verification, acceptance"
status: draft
criticality: medium
verification: test
statement: >-
  Requirements SHALL have stable IDs of the form <PREFIX>-NNN, where PREFIX is
  one of ORG, STD, PHY, NUM, TST, API, AGT, DEP, REF, CI, LIC. Each
  requirement SHALL be a fenced YAML block under docs/requirements/ carrying
  at least id, title, status, criticality, verification, statement and
  acceptance. IDs SHALL NOT be renumbered once assigned.
acceptance: >-
  `uv run tools/trace.py --check` parses every block, validates the required
  keys and allowed enum values, and rejects duplicate or malformed IDs.
source: >-
  docs/strategy/journal/05-organization-standards.md §2.2 and ORG-003;
  docs/strategy/journal/06-maintainer-decisions.md (trace tooling).
parent: null
related: [ORG-004, ORG-005]
notes: >-
  Journal #5 listed only ORG/STD/PHY/NUM/API/AGT; TST was added by the NUM→TST
  renaming and DEP/REF/CI/LIC come from Journals #2 and #3. The prefix list
  here is authoritative. Journal #6 keeps ORG-003/004 unchanged in substance.
```

### ORG-004 — Traceability is enforced and generated

```yaml
id: ORG-004
title: "Every approved test-verified requirement is cited by ≥ 1 test; TRACE.md is generated"
status: draft
criticality: medium
verification: test
statement: >-
  Every approved requirement with verification: test SHALL be cited by at
  least one test, and every ID cited by a test SHALL exist. TRACE.md SHALL be
  generated by tools/trace.py and never hand-edited.
acceptance: >-
  CI (`uv run tools/trace.py --check`) fails when an approved test-verified
  requirement has zero citing tests, when a test cites an unknown ID, or when
  the committed TRACE.md differs from the generated one.
source: >-
  docs/strategy/journal/05-organization-standards.md §2.2 and ORG-004;
  docs/strategy/journal/06-maintainer-decisions.md.
parent: ORG-003
related: [AGT-001]
notes: >-
  Journal #6: start with tools/trace.py (to be built in M0, ~150 lines per
  Journal #5) and write ADR-0010 (docs/adr/0010-requirements-tooling.md) evaluating StrictDoc
  and OpenFastTrace, revisited at M2. Their fit is UNVERIFIED. Test citation
  syntax is `/// Verifies: <ID>` (Rust) and `# Verifies: <ID>` (Python);
  Journal #5's TL;DR form `// REQ: <ID>` is superseded.
  ADOPTED WITH CONDITIONS 2026-10-20 (judge ruling on PR #19; ADR-0010):
  allow trace.py to accept named CI-gate evidence in place of a citing test
  for requirements that a CI gate enforces. Evidence (WP6 requirement gap
  table and every progress review since, m3-newtonian-nbody): STD-001…011,
  TST-001, DEP-001/002/003 and ORG-008 have no citing test because fmt,
  clippy, deny, MSRV and DCO jobs enforce them; DEP-006 is enforced by the
  wasm32 job and is uncited too (progress review after WP18). Conditions:
  (1) gate evidence counts only for the tool-verdict requirements STD-001…011,
  TST-001, DEP-001/002/003/006 and ORG-008, and never for PHY/NUM/REF/API;
  (2) a human-owned `verified_by_gate: workflow/job[/step]` field, and
  trace.py --check fails if the target is missing; (3) crit:high counts only
  once the gate is a required check pinned to the default branch (#12),
  shown as "gate (unpinned)" until then and not counted toward moving past
  draft; (4) TRACE.md lists gate evidence separately from test evidence.
```

### ORG-005 — MADR 4.0.0 decision records

```yaml
id: ORG-005
title: "Significant decisions recorded as MADR 4.0.0 ADRs naming their Confirmation check"
status: draft
criticality: low
verification: inspection
statement: >-
  Significant decisions SHALL be recorded as MADR 4.0.0 ADRs in docs/adr/
  named NNNN-title-with-dashes.md, and each ADR SHALL name its Confirmation
  check where one exists.
acceptance: >-
  Every file in docs/adr/ follows the MADR 4.0.0 template; the PR template asks
  for the Confirmation check.
source: >-
  docs/strategy/journal/05-organization-standards.md §2.3 and ORG-005.
parent: null
related: [ORG-003]
notes: >-
  ADRs as filed in docs/adr/: 0000 use-madr, 0001
  units-frames-time-scales-as-newtypes (Journal #6: home-grown newtypes, uom
  not used), 0002 real-scalar-and-precision-modes, 0003
  time-scales-hifitime-plus-erfa-port, 0004 test-vector-provenance-format,
  0005 contributions-dco-now-cla-later, 0006 toolchain-and-msrv, 0007
  agents-md-canonical, 0008 integrator-strategy, 0009
  reference-oracles-and-gpl-isolation, 0010 requirements-tooling (the
  "000x-requirements-tooling" placeholder of Journal #6), 0011
  precession-observable-and-frames, 0012 special-relativity-rungs, 0013
  benchmark-and-long-run-infrastructure, 0014 per-body-contribution-protocol,
  0015 evidence-gated-merges. Journal #5's proposed seed numbering
  (e.g. 0002 time scales, 0003 reference implementations) is superseded.
  2026-11-23: .github/PULL_REQUEST_TEMPLATE.md asks for the ADR's Confirmation
  check, and the adr-proposal issue form has a required Confirmation field.
```

### ORG-006 — Milestones and label taxonomy

```yaml
id: ORG-006
title: "Milestones map to ladder rungs and list requirement IDs; issues use labels.yml taxonomy"
status: draft
criticality: low
verification: inspection
statement: >-
  Milestones SHALL map to roadmap rungs and list their requirement IDs. Issues
  SHALL use the label taxonomy defined in .github/labels.yml, synced by an
  Action.
acceptance: >-
  Every milestone description lists requirement IDs and an exit criterion;
  .github/labels.yml exists and the label-sync job passes.
source: >-
  docs/strategy/journal/05-organization-standards.md §2.4–2.5 and ORG-006.
parent: null
related: [ORG-002]
notes: >-
  M0–M5 in Journal #5 are a first pass, to be expanded to the kickoff ladder.
  EndBug/label-sync maintenance status is UNVERIFIED.
  2026-11-23: .github/labels.yml and the issue forms under
  .github/ISSUE_TEMPLATE/ exist, checked by tools/tests/test_repo_meta.py. Not
  done: there is no label-sync job (OI-54 open), and the GitHub milestone
  descriptions are incomplete (checked 2026-11-23): M0, M5 and M6 name no
  requirement ID, M1 to M4 name only some of their key list (PHY-001 and
  NUM-023; PHY-004..011; PHY-012/013; PHY-014), and only M1 and M4 state an
  exit criterion, so M0 has none.
```

### ORG-007 — Software classification and tailoring

```yaml
id: ORG-007
title: "TAILORING.md: NPR 7150.2 Class D/E-equivalent, ECSS-criticality-inspired, no compliance claim"
status: draft
criticality: low
verification: inspection
statement: >-
  The project SHALL document a software classification in
  docs/requirements/TAILORING.md: NPR 7150.2 Class D/E-equivalent and
  ECSS-criticality-inspired, without claiming compliance with either.
acceptance: >-
  TAILORING.md exists, states the classification and contains an explicit
  no-compliance-claim statement. Crates tagged crit:high require a
  reference-comparison test against an independent implementation plus a
  published-value test.
source: >-
  docs/strategy/journal/05-organization-standards.md §2.1 and ORG-007; NASA
  NPR 7150.2D; ECSS-E-ST-40C Rev.1 (30 April 2025).
parent: null
related: [ORG-003]
notes: >-
  UNVERIFIED: which NPR 7150.2 SWEs apply at Class D/E (Appendix C not
  reviewed); the exact ECSS-Q-ST-80C Table D-1 criticality definitions; whether
  Q-ST-80C is now at Rev.2.
  2026-11-23: TAILORING.md written. It reads "crates tagged crit:high" as code
  implementing a `high` requirement, because no crate carries a criticality
  tag, and it records that no tool checks the published-value plus
  reference-comparison rule.
```

### ORG-008 — DCO sign-off on every commit (revised)

```yaml
id: ORG-008
title: "Every commit carries a DCO Signed-off-by, checked in CI"
status: draft
criticality: high
verification: test
statement: >-
  Every commit SHALL carry a Developer Certificate of Origin sign-off
  (Signed-off-by:), checked in CI by the DCO GitHub App or an equivalent
  Action. Agent-authored commits SHALL be signed off by the human or
  organization operating the agent. Because a trailer alone proves nothing,
  every commit SHALL also be signed (SSH or OpenPGP) by a key registered in
  .github/signing/ whose delegation record names that operator, and CI SHALL
  verify the signature and the record.
acceptance: >-
  The DCO check and the `signed-commits` check are required status checks on
  main; a PR containing a commit without a valid Signed-off-by trailer fails
  `dco`, and, once .github/signing/delegations.toml is in `enforce` mode, a
  commit that is unsigned, signed by an unregistered key, outside its
  delegation's validity window, or signed off by someone other than the
  delegating operator fails `signed-commits`.
source: >-
  docs/strategy/journal/06-maintainer-decisions.md (ORG-008 revised);
  docs/strategy/journal/05-organization-standards.md ORG-008 (original).
parent: null
related: [ORG-010, ORG-009, STD-011]
verified_by_gate: "ci/dco/Check sign-off trailers"
notes: >-
  REVISED by Journal #6. The original Journal #5 text required a signed CLA
  checked by cla.yml; the CLA is deferred to ORG-010. Consequences for Journal
  #5's proposals: the branch-protection required check `cla` becomes `dco`; the
  `cla:signed` label and cla.yml are not used until ORG-010 is enforced.
  REVISED 2026-11-14 by ADR-0015 / ADR-0005 revision (decision of 2026-10-14
  in #12): signing keys and delegation records, checked by
  tools/verify_signatures.py (.github/workflows/signatures.yml). The check
  starts in `report` mode (warnings only) so that it can be made required
  without blocking open PRs; it enforces nothing until a maintainer
  registers the agents' keys and switches delegations.toml to `enforce`.
  Until then only the trailer is enforced.
```

### ORG-009 — Evidence-gated, agent-led merges (revised)

```yaml
id: ORG-009
title: "Evidence-gated, agent-led merges; humans own the meta surface"
status: draft
criticality: high
verification: test
statement: >-
  A PR, whether authored by an agent or a human, SHALL merge to main when every
  required evidence check passes: the STD-* gates, traceability (ORG-004),
  vector provenance (TST-002/003), commit signatures and delegation records
  (ORG-008), the ratchet (TST-006), the hold check, and the physics/oracle
  comparisons within their stated tolerances. Agents MAY open, lead and merge
  PRs. A maintainer review SHALL be required only for PRs that touch the meta
  surface (ORG-011) or that the ratchet flags (TST-006).
acceptance: >-
  1. The main ruleset requires the evidence checks. Required workflows are
  pinned to the default branch, and checker scripts are executed from the base
  SHA. 2. There is 0 required review outside the CODEOWNERS meta surface and
  the ratchet's approval findings. 3. GITHUB_TOKEN is read-only, agent tokens
  cannot write rulesets, and label changes by non-maintainers cannot clear a
  hold, grant golden-change or pass a ratchet finding. 4. `hold` is a required check. Anyone
  can set a hold (fail-safe; #12 says "only maintainers can set or clear",
  and a hold set by a non-maintainer can only make a PR stricter), and only a
  maintainer can clear one, whoever set it. It is re-evaluated on every label
  change and push, and in the merge queue when the queue is enabled. 5. No merge-queue delay:
  PRs merge as soon as all checks pass (maintainer decision 2026-10-14).
source: >-
  GitHub issue #12 (maintainer choice 2026-10-14, "data-gated + human-owned
  meta"); red-team review, Journal #9; ADR-0015.
parent: null
related: [ORG-004, ORG-008, ORG-011, TST-004, TST-006, AGT-001]
notes: >-
  REVISED by ADR-0015 (#12). Replaces "agent-authored PRs need approval from
  at least one human maintainer". Implementation: .github/CODEOWNERS (meta
  surface), .github/workflows/hold.yml (`hold`), ratchet.yml (`ratchet`,
  `ratchet (test count)`), signatures.yml (`signed-commits`), with checkers
  tools/governance.py, tools/ratchet.py and tools/verify_signatures.py run
  from a base-SHA checkout. Acceptance items 1, 3 (ruleset and token parts)
  and the merge-queue part of 4 are repository settings that only a
  maintainer can apply; ADR-0015 lists them. Until they are applied this
  requirement is not met, whatever CI reports. Residual risk: a maintainer
  check can only tell people apart by GitHub account, so agents must not run
  under a maintainer's account (ADR-0015, "Agent identities"). Acceptance 4
  and 5 together need a merge queue with group size 1 and no wait, or no
  queue (then a hold set while a merge is already in flight is not seen).
```

### ORG-010 — Contributor License Agreement (deferred)

```yaml
id: ORG-010
title: "CLA (individual and corporate) drafted, counsel-reviewed, then enforced in CI"
status: draft
criticality: high
verification: test
statement: >-
  A Contributor License Agreement (individual and corporate, derived from the
  Apache ICLA/CCLA with the ASF name replaced) SHALL be drafted, including an
  explicit clause on AI-generated contributions, and SHALL be reviewed by
  counsel before CI enforces it. Once enforced, every PR SHALL be checked
  automatically for a signed CLA, and agent-authored PRs SHALL be attributable
  to a signing human or organization.
acceptance: >-
  Deferred. When activated: counsel sign-off is recorded in the CLA ADR, the
  CLA check is a required status check, and a PR from an unsigned contributor
  fails it.
source: >-
  docs/strategy/journal/06-maintainer-decisions.md (new ORG-010);
  docs/strategy/journal/05-organization-standards.md §5 and ORG-008 (original
  CLA text).
parent: ORG-008
related: [ORG-009]
notes: >-
  NEW in Journal #6; future requirement, not enforced in M0. Journal #5's
  proposed mechanism (ADR-0005): contributor-assistant/github-action with
  signatures in a private Proper-Time-Physics-Institute/cla-signatures repo.
  Whether and how CLAs cover agent-authored code is UNVERIFIED and needs
  counsel.
```

### ORG-011 — Human-owned meta surface

```yaml
id: ORG-011
title: "Maintainers own the files that define the evidence"
status: draft
criticality: high
verification: test
statement: >-
  A maintainer review SHALL be obtained, by the governance convention that
  CODEOWNERS records (not a GitHub gate; the ruleset requires the status
  checks only), for: `tests/goldens/`,
  `ci/` (except `/ci/corpus/` and `/ci/**/README.md`, below), `.github/`,
  `tools/trace.py`, the lint scripts `tools/lint_*.py`,
  `tools/check_layers.py`, `tools/validate_scenarios.py`, the governance
  checkers `tools/ratchet.py`, `tools/governance.py` and
  `tools/verify_signatures.py`, the pytest files of these checkers
  (`tools/tests/conftest.py`, `tools/tests/test_trace.py`,
  `tools/tests/test_lints.py`, `tools/tests/test_lint_canary.py`,
  `tools/tests/test_check_layers.py`, `tools/tests/test_validate_scenarios.py`,
  `tools/tests/test_ratchet.py`, `tools/tests/test_governance.py`,
  `tools/tests/test_verify_signatures.py`), `tools/canary/`, `tools/pyproject.toml`,
  `tools/uv.lock`, the pytest configuration files at any depth under tools/
  (`tools/**/pytest.toml`, `tools/**/.pytest.toml`, `tools/**/pytest.ini`,
  `tools/**/.pytest.ini`, `tools/**/tox.ini`, `tools/**/setup.cfg`,
  `tools/**/pyproject.toml`), `.config/nextest.toml`, `clippy.toml`, `rustfmt.toml`, `deny.toml`,
  `rust-toolchain.toml`, `REUSE.toml`, `LICENSE*`, `LICENSES/`, `NOTICE`,
  `CONTRIBUTING.md`, every `AGENTS.md` and `CLAUDE.md`. Changes
  to the `status` or `verified_by_gate` field of any requirement, and to the
  `statement` or `acceptance` (where values and tolerances live) of a PHY or
  NUM requirement, SHALL need a maintainer approval through the ratchet
  (TST-006), because CODEOWNERS cannot see fields. The data pins
  `tests/data/MANIFEST.toml`, the oracle corpus `/ci/corpus/` and the READMEs
  `/ci/**/README.md`, the test vectors `tests/vectors/` (including
  `tests/vectors/schema.json`), the vector harness
  `crates/ferroastro-vectors/` and the decisions `docs/adr/` SHALL need a
  maintainer approval of the head through the ratchet (`approval_paths` in
  `ci/ratchet.toml`) instead of a Code Owner review; CODEOWNERS leaves them
  unowned. Editing a golden value or tolerance in `tests/vectors/` also
  needs the `golden-change` label (TST-004), independently of this
  approval.
acceptance: >-
  A PR that edits a listed path is not merged without a maintainer approval;
  the reviewer and maintainer sessions enforce this by convention, since the
  "Protect Main" ruleset has Code Owner review off. A canary PR that changes a requirement status, or a PHY.md or
  NUM.md statement, fails `ratchet` until a maintainer approves its head. A
  canary PR outside the surface merges on checks alone. A canary PR that
  edits `tests/data/MANIFEST.toml`, a file under `ci/corpus/`, a README under
  `ci/`, a file under `tests/vectors/`, a file under
  `crates/ferroastro-vectors/` or a file under `docs/adr/` fails `ratchet`
  until a maintainer (ptpi-reviewer[bot] included) approves its head. pytest
  checks that .github/CODEOWNERS covers this list,
  names exactly the logins in .github/governance/maintainers.txt, and leaves
  only `/ci/corpus/` and `/ci/**/README.md` owner-less, as its last lines.
source: >-
  GitHub issue #12 §2; red-team review, Journal #9; ADR-0015.
parent: ORG-009
related: [TST-004, TST-006, ORG-005]
notes: >-
  NEW (ADR-0015). Beyond the list in #12 this adds the files that equally
  define what CI checks or which tests run: tests/goldens/,
  tests/data/MANIFEST.toml, the remaining checker scripts and the new
  governance checkers, tools/canary/, the ruff/mypy configuration in
  tools/pyproject.toml, the nextest profiles, clippy.toml and rustfmt.toml,
  and crate-level AGENTS.md files; also the pytest files that test the
  checkers (a weakened checker test would let a weakened checker pass), the
  tools/ lockfile, and crates/ferroastro-vectors, which loads the vectors
  and applies their tolerances. Other tests are not on the surface; deleting
  one is a ratchet finding (TST-006). The root Cargo.toml (workspace lints) is
  not on the surface because every dependency change touches it; the lint
  canary (STD-003) guards its lint keys. The canary PRs are run by a
  maintainer after the rulesets are applied. Founder decision 2026-12-26,
  "Move to ratchet (Recommended)": GitHub CODEOWNERS cannot name a GitHub App,
  so the data pins and the ci/ corpus and READMEs left CODEOWNERS for the
  ratchet's `approval_paths`, which a ptpi-reviewer[bot] approval of the head
  clears. Oracle scripts, Dockerfiles, runners, scenarios and goldens under
  ci/, and all of .github/, stay owned by the human maintainers. Founder
  decision 2026-12-26, "Keep convention, fix docs (Recommended)": Code Owner
  review stays a written rule, followed by the reviewer and maintainer
  sessions, not a GitHub gate; the "Protect Main" ruleset requires the status
  checks, ratchet among them, so the approval_paths are enforced by CI.
  Founder decision 2026-12-27, "Move ADRs + vectors (Recommended)": the
  decisions (docs/adr/), the test vectors (tests/vectors/) and their harness
  (crates/ferroastro-vectors/) left CODEOWNERS for the same `approval_paths`.
  The golden-change label rule for a golden value or tolerance in
  tests/vectors/ (AGENTS.md rule 1; ADR-0015, "Who applies golden-change")
  and the ratchet's existing vector checks (downgrade, widening, value jump,
  deletion, a generated_by SHA in the PR rejected) are unchanged. All
  checkers, .github/, the ci/ oracle scripts, Dockerfiles, runners,
  scenarios and goldens, and tests/goldens/ stay owned by the human
  maintainers. Closed gap (founder decision 2026-12-27, ratchet follow-up):
  the approval_paths check used to compare only the bytes of paths that
  resolved to regular files, so it missed an added dangling symlink, a
  change to the executable bit alone, and a file or a glob's top directory
  (such as `docs/adr`) replaced by a symlink to identical content. It now
  compares git tree entries (path, mode, blob id): `static` reads the
  merge-base and head commits with `git ls-tree -r --full-tree` from the
  head checkout (`git_path_findings`), and trees given on disk are read the
  same way with `os.lstat` and `readlink`, never following a symlink
  (`fs_entries`). Every entry added, removed, or changed in mode (100644,
  100755, 120000) or blob is an approval finding; a subdirectory replaced
  by a symlink reads as its files removed plus the link added. Because git
  entries do not show how a file is checked out, `.gitattributes` at any
  depth (eol, ident, filters can change the checked-out bytes of an
  approval file with no entry change) is itself on `approval_paths`. Tests:
  `test_symlink_and_mode_changes_*`, `test_gitattributes_is_an_approval_path`
  and `test_static_cli_reads_the_committed_trees_not_the_checkout` in
  tools/tests/test_ratchet.py.
```
