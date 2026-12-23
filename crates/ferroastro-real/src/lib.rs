// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Deprecation shim for `ferro-fidelity-real` (ADR-0017, amending ADR-0002).
//!
//! The [`Real`] trait and its backends (f64, double-double, nightly f128), the error-free
//! transformations and compensated summation moved to the `ferro-fidelity-real` crate of
//! [ferro-fidelity](https://github.com/Proper-Time-Physics-Institute/ferro-fidelity). FerroAstro
//! depends on it at the pinned commit `02473a87365297b4256761cb4ea492e79bed22bd` (root
//! `Cargo.toml`; first pinned at `c4e7fd431acd4e4c0fe72d123b4b0fb95d0cc91f`, re-pinned on 2026-12-23). This crate is a pure re-export with no code of its own; the features `std`,
//! `libm` and `f128` forward to the features of the same names there.
//!
//! **Removal:** when FerroAstro's milestone M3 exits, this crate is deleted and FerroAstro's
//! crates depend on `ferro-fidelity-real` directly.

#![no_std]

pub use ferro_fidelity_real::*;
