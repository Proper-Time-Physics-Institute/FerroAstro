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

## State: O0, smoke family and workflow entry

| Part | State |
|---|---|
| Base image and JDK | Pinned: Eclipse Temurin JDK 21.0.13.1+2 on Ubuntu 24.04, by index digest |
| Orekit 14.0 and Hipparchus 5.0 jars | Pinned: Maven Central URL and SHA-256 per jar (8 jars) |
| Runner | `CorpusRunner.java`, two families (`provenance`, `smoke`) |
| Data (leap seconds, EOP) | Pinned in `tests/data/MANIFEST.toml` (`usno-tai-utc`, `usno-finals2000a-all`; founder sign-off 2026-12-23), mounted read-only at run time, never in the image |
| Smoke family (one date, one frame transform) | Done: corpus `ci/corpus/orekit14/orekit14-smoke.csv`, data rows pinned by SHA-256 in `tools/tests/test_orekit14_smoke.py` |
| `oracle: orekit14` in the manual `oracles` workflow, with the byte-identical `check` job | Done: `tools/oracles/run_oracles.sh orekit14`, the workflow's `orekit14` choice, and the `check` job's comparison with `ci/corpus/orekit14` |

Like every oracle image it is built only by hand or by the manual `oracles` workflow, never on a
pull request.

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
docker run --rm --network none --read-only --tmpfs /tmp --user "$(id -u):$(id -g)" \
  -e FA_ORACLE_IMAGE_DIGEST=<digest> -e FA_ORACLE_RUNNER_SHA="$(git rev-parse HEAD)" \
  -v "$(realpath "$out"):/out" fa-oracle-orekit14:local-<yyyymmdd> provenance /out
```

`run_oracles.sh build` stages only this directory and `tools/oracles/*.py`, refuses any FerroAstro
build artefact, and never pushes. The block above shows the `provenance` family by hand; the
smoke corpus is regenerated with `run_oracles.sh orekit14` (below), which runs the same flags.

## Runner contract

`CorpusRunner FAMILY OUT_DIR [INPUT ...]` writes `OUT_DIR/orekit14-<family>.csv`:

* a provenance header of `#` lines: the file's REUSE lines (FerroAstro output, Apache-2.0), tool, family, Orekit and Hipparchus versions and commits, JDK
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
| `smoke` | `quantity,value` at 2020-01-01T00:00:00 UTC: UTC−TAI, TT−TAI, UT1−TAI, the EOP UT1−UTC, pole x/y and NRO dX/dY corrections, the GCRF → ITRF (IERS 2010, simple EOP) rotation as quaternion and matrix, and the ITRF image of the GCRF point (7·10⁶ m, 0, 0); every value as Java hex-float text | inputs `usno-tai-utc.dat` then `usno-finals2000A.all`, as pinned |

The smoke family copies its two inputs under the names Orekit's default loaders recognise
(`tai-utc.dat`, `finals2000A.all`) into a private directory and builds an explicit
`LazyLoadedDataContext` on that directory only: no `orekit-data`, no `DataContext.getDefault()`.
The IERS 2010 precession-nutation tables it uses come from inside the pinned Orekit jar
(pinned by its SHA-256 in the `Dockerfile`). Founder decision, 2026-12-24: question "may the smoke
test use the IERS 2010 tables inside the pinned Orekit jar?", answer "Allow in the oracle
(Recommended)". In-jar use is allowed inside this oracle image only, pinned through the jar's
SHA-256 and cited; anything the Rust port uses (O3) still fetches the tables from the IERS and pins
them by SHA-256 (the 2026-12-18 approval of the IERS Conventions tables, OREKIT-PORT-PLAN.md §7).

Run it and compare the data rows with the committed corpus:

```sh
FA_DATA_DIR=/path/to/pinned/data tools/oracles/run_oracles.sh orekit14 target/orekit14-out
(cd tools && uv run python -m oracles.compare_goldens ../target/orekit14-out ../ci/corpus/orekit14 \
  orekit14-smoke.csv)
```

`run_oracles.sh orekit14` checks the two USNO inputs against their MANIFEST pins
(`fetch_jpl.py --verify-only`), builds the image, runs every corpus family with the inputs mounted
read-only and no network, and writes `MANIFEST.json` on the host from each output's provenance
header (`tools/oracles/orekit14_manifest.py`, CI-003). The container runs with `--read-only`, a
tmpfs `/tmp` and no network.

The manual `oracles` workflow does the same on a GitHub-hosted runner when dispatched with `oracle:
orekit14`, and its `check` job compares the data rows. That choice is opt-in and never part of
`all`: the two USNO files are dated snapshots of files USNO rewrites (`finals2000A.all` weekly), so
the workflow can fetch them only while USNO still serves the pinned bytes; afterwards `fetch_jpl.py`
refuses the new bytes (FA-E0201). Founder decision, 2026-12-24: asked what counts as O0's exit
evidence, the founder answered "Local host run (Recommended)": the recorded local run on the host
with the pinned USNO copies is the exit evidence, and the GitHub `oracle: orekit14` dispatch stays
opt-in (not in the default `all`) and is used while USNO serves the pinned bytes. The run of record
is on the host that keeps the pinned copies (`PTPI/fa-data`, with a Tower backup).

The committed corpus lives in `ci/corpus/orekit14/`. It is not in `ci/golden/`, because every
`ci/golden/<tool>/` directory is an output of the nightly run that `tools/oracles/drift.py` compares
every night (and `test_oracles.py` requires a nightly step for each), while this corpus is
regenerated only by `run_oracles.sh orekit14`, by hand or from the manual `oracles` workflow. It is not in `tests/goldens/` or
`tests/vectors/` either: those hold values FerroAstro's own tests load as physics oracles with
provenance (ADR-0004), and the corpus is a parity record of what Orekit returns. Port crates will
read their corpora from here (ADR-0021 §5).

On 2026-12-24 the smoke family ran twice in one image and once in an image rebuilt with
`--no-cache` (a different image digest); all three gave byte-identical data rows (SHA-256
`87c77364…d279c`).

O0 exit evidence (run of record): the run of `tools/oracles/run_oracles.sh orekit14` on the host
that keeps the pinned USNO copies (`PTPI/fa-data`), at commit
afffc4c66e867724d721665e0771ed0914a3903a, image
`sha256:ee8137ffa5bd5470152a51fed30b327bf567b2b63268d4ee11a8c5e8a13c1609`, run twice on 2026-12-25
with identical results: data-row SHA-256
`87c773648e23da94b4b46f67ee2c4618325c981f2d6cbf69bd88d9a0857d279c`, the same as the committed corpus
(`compare_goldens`: IDENTICAL), with valid CI-003 manifests. The committed corpus header comes from
that run.

On 2026-12-18 two runs of `provenance` in a locally built image gave byte-identical files, and its
eight SHA-256 values equal the `Dockerfile` pins.
