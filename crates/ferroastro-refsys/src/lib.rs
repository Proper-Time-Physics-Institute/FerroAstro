// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Reference systems of the Orekit port lane (ADR-0021; OREKIT-PORT-PLAN.md O2–O4).
//!
//! This is a port crate of the Orekit lane (ADR-0021 §8). The files that come from upstream say
//! so in their own headers, with the upstream copyright lines; this file and `error.rs` are the
//! institute's own. `PORTING.md` maps every file and every upstream name to its Rust item, and
//! `PARITY-CONTRACT.md` states what the `orekit14` corpus tests enforce (ORK-007).
//!
//! The first O2 unit (founder decision 2026-12-26, "Start no-interp parts (Recommended)") holds the
//! duration and calendar types, which need no ferro-fidelity numerics:
//! [`time::TimeOffset`], [`time::DateComponents`] and [`time::Month`].
//!
//! Java semantics that reach the output are kept: 64- and 32-bit two's-complement wrap-around,
//! truncating integer division, Java's double-to-integer casts and rounding. Every fallible
//! operation returns a [`RefsysError`] with a stable `FA-E17xx` code instead of throwing.
#![forbid(unsafe_code)]

mod error;
mod fast_long_formatter;
pub mod time;

pub use error::RefsysError;
