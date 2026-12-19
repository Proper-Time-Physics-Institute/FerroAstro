<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Orekit 14 port oracle (`orekit14`)

The parity oracle of the Orekit port lane ([ADR-0021](../../../docs/adr/0021-orekit-port.md) §5,
D-8; requirement ORK-004; phase O0 of
[OREKIT-PORT-PLAN.md](../../../docs/strategy/OREKIT-PORT-PLAN.md)). It records what Orekit 14.0
returns for a named input corpus, so that each port crate can be checked against those recorded
outputs. It shows that the port reproduces Orekit, not that Orekit is right: physical correctness
keeps coming from FerroAstro's independent oracles (ADR-0021 §5, "Independence").

This image is separate from [`ci/oracles/orekit`](../orekit/), which stays at Orekit 13.1.9 /
Hipparchus 4.0.3 as the REF-006 oracle for the ladder. A re-pin of this image never moves ladder
evidence.

## State: skeleton (O0, first PR)

| Part | State |
|---|---|
| Base image and JDK | Pinned: Eclipse Temurin JDK 21.0.13.1+2 on Ubuntu 24.04, by index digest |
| Orekit 14.0 and Hipparchus 5.0 jars | Pinned: Maven Central URL and SHA-256 per jar (8 jars) |
| Runner | `CorpusRunner.java`, one family (`provenance`) |
| Data (leap seconds, EOP) | Not yet: approved in OREKIT-PORT-PLAN.md §7, pins come in a later O0 PR |
| Smoke family (one date, one frame transform) | Not yet: needs the data pins |
| `oracle: orekit14` in the manual `oracles` workflow, with the byte-identical `check` job | Not yet |

No workflow builds or runs this image. Like every oracle image it is built only by hand or by the
manual `oracles` workflow, never on a pull request.

## Pins

| What | Pin | Where |
|---|---|---|
| Base image | `eclipse-temurin:21.0.13.1_2-jdk-noble@sha256:a14f6874…2138` | `Dockerfile` `FROM` |
| `org.orekit:orekit:14.0` | SHA-256 `14a2095c…b00f` | `Dockerfile` `ADD --checksum` |
| `org.hipparchus:hipparchus-{core,geometry,ode,fitting,optim,filtering,stat}:5.0` | one SHA-256 each | `Dockerfile` `ADD --checksum` |
| Orekit source | tag `14.0`, commit `884e7fdd3d818bbc119f72964bc22e58d46bd685` | provenance header only |
| Hipparchus source | tag `5.0`, commit `3d7453207292e93c81fe737abb3a47491fa5a773` | provenance header only |

The seven Hipparchus modules are the runtime dependencies that Orekit 14.0's `pom.xml` declares
(its other dependencies are test-scoped). Orekit 14.0 and Hipparchus 5.0 are compiled for Java 21
(class-file version 65), so the image uses a JDK 21 base instead of the Debian bookworm base of
`ci/oracles/orekit`. Each jar's SHA-256 was computed on 2026-12-18 from a download whose SHA-1
matched the `.sha1` file beside it on Maven Central. The image contains no Orekit or Hipparchus
source.

## Build and run

```sh
tools/oracles/run_oracles.sh build orekit14       # prints the image digest
out=target/orekit14-out; mkdir -p "$out"
docker run --rm --network none --user "$(id -u):$(id -g)" \
  -e FA_ORACLE_IMAGE_DIGEST=<digest> -e FA_ORACLE_RUNNER_SHA="$(git rev-parse HEAD)" \
  -v "$(realpath "$out"):/out" fa-oracle-orekit14:local-<yyyymmdd> provenance /out
```

`run_oracles.sh build` stages only this directory and `tools/oracles/*.py`, refuses any FerroAstro
build artefact, and never pushes. A `run_oracles.sh orekit14` subcommand comes with the workflow
entry.

## Runner contract

`CorpusRunner FAMILY OUT_DIR [INPUT ...]` writes `OUT_DIR/orekit14-<family>.csv`:

* a provenance header of `#` lines: tool, family, Orekit and Hipparchus versions and commits, JDK
  build, runner commit (`FA_ORACLE_RUNNER_SHA`), image digest (`FA_ORACLE_IMAGE_DIGEST`), and the
  SHA-256 of every input file;
* then the data rows, starting with a CSV column line.

A regenerated corpus must reproduce the data rows byte for byte; the header names the run and may
differ. Corpus families call Orekit's documented API only, read plain input files, and never
contain code taken from Orekit or Hipparchus. Inputs and data are mounted read-only and the
container runs without network.

| Family | Rows | Needs |
|---|---|---|
| `provenance` | one per jar on the class path: file name, `Bundle-Version`, SHA-256 | nothing |

On 2026-12-18 two runs of `provenance` in a locally built image gave byte-identical files, and its
eight SHA-256 values equal the `Dockerfile` pins.
