---
status: proposed
date: 2026-11-30
decision-makers: maintainer (FerroAstro issue #70, items 18–20; decisions of 2026-11-30)
---
<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# `Real` scalar moves to ferro-fidelity

Amends: ADR-0002 (`Real` scalar trait and precision modes).
Related: [#70](https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/70) items 18–20, ferro-fidelity `docs/governance/MOVE-PLAN-ferroastro-real.md` and ferro-fidelity ADR-0006 (versioning, pinning and deprecation shims), DEP-007, DEP-012, NUM-006, `docs/validation/float-reproducibility.md`.

## Context and Problem Statement
ADR-0002 made `Real` a crate-owned trait with f64, double-double and nightly f128 backends, implemented in `crates/ferroastro-real`. That crate has no FerroAstro dependencies and nothing astrodynamical in it, and other Proper-Time Physics Institute projects need the same scalar backends. [ferro-fidelity](https://github.com/Proper-Time-Physics-Institute/ferro-fidelity) is the institute's repository for such shared numerical code. It imported the crate with its history as `ferro-fidelity-real` (merged on its `main` at `c4e7fd431acd4e4c0fe72d123b4b0fb95d0cc91f`, from FerroAstro `2dafac1`). Where does `Real` live now, how does FerroAstro depend on it, and what happens to FerroAstro's guarantees and requirements that rested on the crate?

## Decision Drivers
* FerroAstro's results are bit-for-bit reproducible for a given build (`docs/validation/float-reproducibility.md`); a dependency on code in another repository must not weaken that.
* Dependents of `ferroastro-real` (every crate from ferroastro-core up) should not have to change in the same PR.
* Requirement evidence must stay traceable: `trace.py --check` passes in both repositories.
* No release exists in either repository (both at 0.0.0), so a shim's life cannot be counted in releases.

## Decision Outcome
1. **Location.** `Real`, its backends (f64, double-double, nightly f128), the error-free transformations and `Neumaier` live in `ferro-fidelity-real`. ADR-0002's decision is unchanged in substance (one crate-owned trait, precision as a type parameter, the same backends); only the owning repository changes.
2. **Pinning rule.** Until ferro-fidelity 0.1.0, FerroAstro depends on a git commit pinned by its **full SHA** (`git = "https://github.com/Proper-Time-Physics-Institute/ferro-fidelity", rev = "<40 hex digits>"`), never a branch or tag; `Cargo.lock` records the same commit. The first pin is `c4e7fd431acd4e4c0fe72d123b4b0fb95d0cc91f`. A bump changes only the SHA (and the lockfile) and is made by a PR that runs FerroAstro's full CI, including the nightly f128 job and the wasm32 builds. From 0.1.0, ferro-fidelity ADR-0006 applies (published crate, semver, breaking changes announced by an ADR there); this ADR is then revised.
3. **Source allowlist.** `deny.toml` allows exactly that git source (`[sources] allow-git`); every other unknown git source stays denied.
4. **Reproducibility.** FerroAstro's bit-for-bit guarantee now depends on the pinned ferro-fidelity commit as well as on FerroAstro's own code: a result is reproducible for a FerroAstro commit together with the ferro-fidelity commit it pins. `docs/validation/float-reproducibility.md` says so and names the SHA.
5. **Shim.** `crates/ferroastro-real` stays, under its name and with its features (`std`, `libm`, `f128`, forwarded to the same features of `ferro-fidelity-real`, which is taken with `default-features = false`), as a pure re-export: `pub use ferro_fidelity_real::*;` and no code of its own. It has no build script; its f128 test is gated on `cfg(fa_nightly)`, which only the CI `f128` job sets (`RUSTFLAGS="--cfg fa_nightly"`); the test file allows `unexpected_cfgs` for it. **The shim is removed when FerroAstro's milestone M3 exits**; FerroAstro's crates then depend on `ferro-fidelity-real` directly.
6. **Requirements and tests.** The crate's 14 tests and `tests/vectors/real-backends.toml` moved to ferro-fidelity, where they verify its NUM-002 (from DEP-012), NUM-003 (from the arithmetic part of NUM-006) and DEP-007 (from DEP-007's f128 clause). FerroAstro keeps DEP-007, DEP-012 and NUM-006 unchanged in status, statement and acceptance; their notes point to ferro-fidelity's requirements and the pinned commit. A thin FerroAstro test, `crates/ferroastro-real/tests/pinned.rs`, checks through the shim that the pinned commit still meets them (f64 identical to inherent binary64, an exact double-double product, and, on the pinned nightly, the f128 backend).
7. **What stays in FerroAstro.** Everything outside the crate and its vector file: the Kepler solvers (`ferroastro-analytic`), the Park-2017 estimator (`ferroastro-precession`), the Taylor work (jets and the Taylor integrator), the NUM-006 benchmark band (`NUM006-F64-BENCH-RATIO`) and every test in other crates that exercises `Real` and cites DEP-007 or NUM-006. Later moves of generic code follow the same pattern, each with its own plan and ADR.

### Consequences
* Good: one implementation of the scalar backends for every institute project; FerroAstro's dependents compile unchanged through the shim.
* Good: the pin makes every FerroAstro build reproducible against a known ferro-fidelity commit.
* Bad: fixes in ferro-fidelity reach FerroAstro only through a SHA-bump PR.
* Bad: removing the moved tests lowers FerroAstro's executed test count and deletes tests and vectors, so this PR's `ratchet` and `ratchet (test count)` findings need a maintainer's approval.
* Neutral: the ferro-fidelity evidence for DEP-012 and NUM-006 is checked by ferro-fidelity's CI, not FerroAstro's, at the pinned commit.

### Confirmation
* `Cargo.toml` pins `ferro-fidelity-real` by `rev` (full SHA); `cargo deny check` (`[sources]`) rejects any other git source.
* CI green with the shim: nextest, doctests, clippy, the wasm32 builds (std, and `--no-default-features --features libm`) of `ferroastro-real`, and the `f128` job, which runs `f128_backend_through_shim_squares_exactly` on the pinned nightly with `--no-tests=fail`.
* `crates/ferroastro-real/tests/pinned.rs` (DEP-012, NUM-006, DEP-007); `trace.py --check` in both repositories.
* Review: the shim stays a pure re-export, and is deleted in the PR that records M3's exit.
