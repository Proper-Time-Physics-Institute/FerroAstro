<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# AGENTS.md

Canonical instructions for AI coding agents (and humans) working on FerroAstro (ADR-0007).
Crate-level `AGENTS.md` files add local physics conventions; the nearest file wins.

## Project in one paragraph
FerroAstro is an Apache-2.0 Rust astrodynamics ecosystem, agentic-first, that rebuilds the Fortran/Java
scientific-computing stack. Its flagship is the **Mercury perihelion precession ladder**
([docs/strategy/MISSION.md](docs/strategy/MISSION.md)). Each rung is a requirement with a cited value and tolerance.

## Status
No milestone has exited yet; the state of each one is in
[docs/strategy/ROADMAP.md](docs/strategy/ROADMAP.md), "Milestone status". The Cargo workspace and CI exist, and
the commands below are the ones CI runs (`.github/workflows/ci.yml`).

## Commands (all must pass before a PR)
```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo nextest run --workspace && cargo test --doc --workspace
cargo deny check
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace
(cd tools && uv run ruff check && uv run ruff format --check && uv run mypy .)
reuse lint
(cd tools && uv run python trace.py --check)
```
Tests that need a cached pinned data product (`header.440` and the other `tests/data/MANIFEST.toml`
products, in Rust and in pytest) skip with a message when it is absent, and fail instead when
`FA_REQUIRE_DATA=1`. CI fetches the products and sets it in the `rust`, `msrv` and `python` jobs; the
`python` job also syncs the `goldens` group (pyerfa); see
[docs/standards/testing.md](docs/standards/testing.md) item 9.

## Rules
1. **No bare physical literals in tests.** Load expected values by `id` from `tests/vectors/*.toml`, each with
   source, citation, tolerance and rationale (ADR-0004). Never edit a golden value or tolerance without
   updating its provenance; such PRs need the `golden-change` label.
2. **Cite requirements.** Tests carry `/// Verifies: PHY-004` (Rust) or `# Verifies: PHY-004` (Python).
   Requirement IDs live in [docs/requirements/](docs/requirements/).
3. **Types carry physics.** Use the frame, centre, time-scale and unit newtypes (ADR-0001). Never strip them to
   "make it compile".
4. **State the gauge and frame.** Every force model declares its gauge (PPN isotropic/harmonic by default),
   and every precession result declares its frame, epoch, span and fit model.
5. **No `unsafe`**, no `unwrap` in library code, no panics on user input. Errors use stable `FA-Exxxx` codes.
6. **Dependencies:** run `cargo deny check`. Never add GPL, LGPL or AGPL crates, `nyx-space`, or REBOUND/ASSIST
   bindings. Do not vendor and modify MPL files.
7. **Clean-room:** do not read REBOUND, REBOUNDx, ASSIST or Swiftest source when implementing integrators or force
   models. Work from the papers (DEP-008).
   Orekit is Apache-2.0 and not on this list. ADR-0021 is accepted (2026-12-18), so code may be ported from
   it, with attribution, only from Orekit's own Java sources, and only in the Orekit port lane (ADR-0021 §8:
   the licence-grant check, per-file SPDX provenance and a "Modified" line, the extra terms of the files
   it lists, NOTICE, a `PORTING.md` and `PARITY-CONTRACT.md` per crate). Do not consult the original
   implementations that Orekit credits (SGP4, NeQuick, HARDISP and others) unless their licence is checked
   first. Outside the port lane no code is derived from Orekit. Hipparchus itself is never ported or used as an
   implementation reference, and ferro-fidelity stays clean-room with Hipparchus as its independent
   oracle (ADR-0020 item 7, ADR-0021 D-5). The exception is narrow: Orekit files that Orekit's own
   headers or package docs describe as based on Hipparchus code (ADR-0021 §8 lists them) are ported as
   Orekit files, from the Orekit copy, under the Orekit attribution plus the pertinent Hipparchus NOTICE
   lines, into port crates only; Hipparchus is not an independent check of that logic. Ladder
   crates are never edited from Orekit source, so Orekit stays an independent oracle for them (REF-006).
   The GPL clean-room list above is unchanged.
8. **UNVERIFIED values** listed in [docs/requirements/OPEN-ITEMS.md](docs/requirements/OPEN-ITEMS.md) must not
   be used as test oracles.
9. **Python** under `tools/` must be ruff-clean (lint + format) and pass mypy strict (STD-009).
10. **Commits and merges:** Conventional Commits, with a DCO `Signed-off-by:` from the responsible human or
    organisation, and signed with a key registered in `.github/signing/` whose delegation record names that
    operator (ORG-008, ADR-0005). PRs, agent-authored or not, merge when every required evidence check passes
    (ORG-009, ADR-0015). A maintainer's approval is needed only when the PR touches the meta surface in
    `.github/CODEOWNERS` (ORG-011) or the `ratchet` check flags it (TST-006). The data pins
    (`tests/data/MANIFEST.toml`) and the `ci/` corpus and READMEs are not on CODEOWNERS: the ratchet flags
    them, and a maintainer approval of the head, ptpi-reviewer's included, clears them (founder decision
    2026-12-26, "Move to ratchet (Recommended)"). The decisions (`docs/adr/`), the test vectors
    (`tests/vectors/`) and their harness (`crates/ferroastro-vectors/`) left CODEOWNERS the same way (founder
    decision 2026-12-27, "Move ADRs + vectors (Recommended)"); editing a golden value or tolerance still needs
    the `golden-change` label (rule 1), and the ratchet's vector checks are unchanged. The CODEOWNERS review is
    a governance convention, not a GitHub gate: the "Protect Main" ruleset requires the status checks, `ratchet`
    among them, with Code Owner
    review off (founder decision 2026-12-26, "Keep convention, fix docs (Recommended)"). Never set or clear `hold`
    yourself, never apply `golden-change` to a PR you authored, and never edit a checker to make your own PR
    pass. The maintainer's `golden-change` label is applied by the founder, or by the ptpi-reviewer App only
    under the rule in ADR-0015, "Who applies golden-change" (founder decision, 2026-12-18); it counts only if
    applied after the PR's latest push.

## Where things are
| Path | What |
|---|---|
| `docs/strategy/` | Mission, roadmap, architecture, research journal |
| `docs/requirements/` | Requirement catalogue (YAML blocks), open items, generated TRACE.md |
| `docs/adr/` | Decisions (MADR 4.0.0) |
| `docs/standards/` | Rust, Python and testing standards |
| `crates/` | Rust workspace (from M0) |
| `tests/vectors/` | Golden values with provenance (from M0) |
| `ci/` | Oracle containers, scenarios, goldens (from M3) |
| `tools/` | Python tooling (uv project) |
