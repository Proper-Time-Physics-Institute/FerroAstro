<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Architecture Decision Records

Format: [MADR 4.0.0](https://adr.github.io/madr/), recorded in `NNNN-title-with-dashes.md`. Statuses: `proposed`, `accepted`, `superseded by NNNN`, `deprecated`.
Every ADR names its **Confirmation**, meaning the CI check or test that enforces the decision, where one exists.

| ADR | Title | Status |
|---|---|---|
| [0000](0000-use-madr.md) | Use MADR for decisions | accepted |
| [0001](0001-units-frames-time-scales-as-newtypes.md) | Units, frames and time scales as home-grown newtypes | accepted |
| [0002](0002-real-scalar-and-precision-modes.md) | `Real` scalar trait and precision modes | proposed (amended by 0017) |
| [0003](0003-time-scales-hifitime-plus-erfa-port.md) | Time scales: hifitime plus an ERFA port | proposed |
| [0004](0004-test-vector-provenance-format.md) | Test-vector provenance format | proposed |
| [0005](0005-contributions-dco-now-cla-later.md) | Contributions: DCO now, CLA later | accepted |
| [0006](0006-toolchain-and-msrv.md) | Toolchain pin and MSRV policy | proposed |
| [0007](0007-agents-md-canonical.md) | AGENTS.md is canonical agent guidance | proposed |
| [0008](0008-integrator-strategy.md) | Integrator strategy | proposed |
| [0009](0009-reference-oracles-and-gpl-isolation.md) | Reference oracles and GPL isolation | proposed |
| [0010](0010-requirements-tooling.md) | Requirements traceability tooling | accepted (revisit at M2) |
| [0011](0011-precession-observable-and-frames.md) | Precession observable and frames | proposed |
| [0012](0012-special-relativity-rungs.md) | Special-relativity rung definitions | accepted |
| [0013](0013-benchmark-and-long-run-infrastructure.md) | Benchmark and long-run infrastructure | accepted |
| [0014](0014-per-body-contribution-protocol.md) | Per-body contribution protocol (P-remove) | accepted (provisional until OI-38) |
| [0015](0015-evidence-gated-merges.md) | Evidence-gated merges with a human-owned meta surface | proposed |
| [0016](0016-comparison-models.md) | Comparison models outside the GR ladder (conformal gravity) | accepted |
| [0017](0017-real-scalar-moves-to-ferro-fidelity.md) | `Real` scalar moves to ferro-fidelity (amends 0002) | proposed |
| [0018](0018-earth-orientation-in-ferroastro-erfa.md) | Earth orientation in `ferroastro-erfa` | proposed |
| [0019](0019-lunar-and-tidal-physics-for-de440-reproduction.md) | Lunar and tidal physics for DE440-class reproduction (M5) | proposed |
| [0020](0020-ferroastro-use-of-ferro-fidelity-ode-layer-and-stm.md) | FerroAstro use of the ferro-fidelity ODE layer and the state-transition matrix | proposed |
| [0021](0021-orekit-port.md) | A full port of Orekit into FerroAstro, as a parallel lane | accepted |
| [0022](0022-relativistic-nea-benchmark.md) | A relativistic near-Earth-asteroid benchmark on MPC and Rubin data | proposed |
| [0023](0023-iss-clock-comparison-viewer.md) | An ISS clock-comparison viewer: proper time on the ISS against a ground clock over a laser link | proposed |
