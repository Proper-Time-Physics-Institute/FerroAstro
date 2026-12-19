<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Orekit name map (O-lane index)

The lane-wide name-mapping index of the Orekit port ([ADR-0021](../adr/0021-orekit-port.md) D-6
and §10; requirement ORK-006; phase O0 of [OREKIT-PORT-PLAN.md](OREKIT-PORT-PLAN.md)). The port
uses idiomatic Rust names and chooses its own module tree, so this index tells an Orekit user where
each ported Orekit class and public method went.

**Source of truth.** Each port crate's `PORTING.md` holds the mapping table for that crate. This
file collects the same rows for the whole lane. A PR that adds, renames or removes a row in a
crate's `PORTING.md` makes the same change here (ORK-006).

**State (2026-12-18):** no port crate exists yet, so both tables are empty.

## Crates

One row per port crate, added by the crate's first PR (ADR-0021 §4, phase 1).

| Crate | Phases | `PORTING.md` | Rows |
|---|---|---|---:|

## Index

One row per ported Orekit class or public method. Rows are sorted by Orekit class, then member.

| Orekit 14.0 item | Java file (`src/main/java/org/orekit/…`) | Rust item | Crate | Module | Note |
|---|---|---|---|---|---|

Column rules:

* **Orekit 14.0 item:** `Class` for a type, `Class.method` for a public method, `Class.CONSTANT` for
  a public constant. An overloaded method is one row per overload, with its parameter types in
  parentheses.
* **Java file:** the path below `src/main/java/org/orekit/`, for example `time/AbsoluteDate.java`.
* **Rust item:** the public path inside the crate, for example `time::AbsoluteDate::shifted_by`.
* **Note:** one of the mapping rules of ADR-0021 §10 when it applies, in these words:
  `Field twin` (a `Field*` class and its `double` twin map to one generic item, and both Orekit
  names get a row with the same Rust item), `Result` (an Orekit exception became an error
  variant; give the `FA-Exxxx` code), `enum` or `trait` (a class hierarchy became an enum or a
  trait), `context` (a `DataContext` default became an explicit context argument), `run-time
  frame` (the item uses the run-time frame tree), `wraps <crate>` (the port wraps an existing
  FerroAstro crate, ADR-0021 §6), or `not ported` with the reason (dead code, Java-only
  infrastructure, or a data family not approved under ORK-005).
