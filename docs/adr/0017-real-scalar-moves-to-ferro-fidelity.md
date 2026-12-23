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

### Amendment 2026-12-23: the FFT, and a re-pin

*Founder decision 2026-12-21 (maintainer session questionnaire, ferro-fidelity ADR-0015 Q5, answer "Yes, switch"; recorded at https://github.com/Proper-Time-Physics-Institute/ferro-fidelity/pull/91#issuecomment-7935510955): FerroAstro switches to `ferro-fidelity-fft` and deletes its private FFT, taking its own golden change if its results move. This is ferro-fidelity ROADMAP 8.5, the consumer's side.*

1. **New dependency.** `ferroastro-precession` depends on `ferro-fidelity-fft` (git, full SHA, `default-features = false, features = ["std"]`) at the same commit as `ferro-fidelity-real`. One commit for both keeps one copy of the `Real` trait, because the FFT depends on `ferro-fidelity-real` by path. `deny.toml`'s single allowed git source covers it.
2. **Re-pin.** Both are pinned at `02473a87365297b4256761cb4ea492e79bed22bd` (ferro-fidelity `main` after its steps 5–7, 10 and 11 and sub-steps 8.1–8.4), replacing the first pin `c4e7fd431acd4e4c0fe72d123b4b0fb95d0cc91f`. Among the changes this brings into `ferro-fidelity-real` is the IEEE-consistent double-double arithmetic at zero divisors, infinities, signed zeros and overflow (ferro-fidelity issue #26, PR #87). FerroAstro's full test suite (`cargo nextest run --workspace`: 454 passed, 70 skipped as before) passes unchanged at the new pin, before any FFT change.
3. **The FFT.** `spectral::fft_in_place` keeps its signature and contract (power-of-two lengths, `false` otherwise) and now calls `ferro-fidelity-fft`; the private radix-2 transform (twiddles by recurrence, fused products) is deleted. `park2017::fft_frequencies` builds one `ferro_fidelity_fft::Plan` per search instead of one per call.
4. **No golden change.** The raw FFT bins move by rounding only: about 6e-16 (n = 64) to 5e-13 (n = 65 536) relative 2-norm on seeded data, the old recurrence twiddles' drift. The search only takes the strongest bin and then refines each frequency by minimising the residual sum of squares at the true sample times, so its output is bit-identical: the synthetic NUM-011 case (`num011_park2017_synthetic`) gives the same bits before and after, now pinned by the row PARK17-SYNTH-FFT-FREQUENCY (0x4046ef02234a97fc; review of #101); all 11 FFT-derived frequencies and every printed fit of the DE441 data runs (`data_park2017_horizons`, data tier) were compared word for word before and after, measured once, locally, at this change (CI skips the data tier, and no snapshot is committed). No vector row, tolerance or golden value changes, so no `golden-change` label is needed.
5. Item 7 above still holds: the Park-2017 estimator stays in FerroAstro; only its FFT is ferro-fidelity's.
