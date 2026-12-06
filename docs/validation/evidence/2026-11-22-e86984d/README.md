<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Local data-tier and nightly-tier run of `e86984d` (2026-11-22/23)

**Local run, not CI evidence.** These logs come from one run on a maintainer's machine. No CI job produced them.

| | |
|---|---|
| Commit | `e86984d00a8e7a55961a6c11e1fc025cc414c34c` (`main`, the milestone-audit commit, issue #70) |
| Toolchain | rustc 1.99.0 (`rust-toolchain.toml`), cargo-nextest 0.9.148 |
| Host | Linux 7.0.0-43-generic x86_64, 32 CPUs |
| Environment | `FA_REQUIRE_DATA=1` |
| Time | 2026-11-22T16:15:05Z to 2026-11-23T09:27:30Z |

Files:

- `ENV.txt`: the environment record above, with the start and end times and each tier's exit code.
- `data-tier.log`: the `data` nextest profile (`cargo nextest run --workspace --profile data --run-ignored only`, as `.config/nextest.toml` documents it). 38 tests run, 38 passed (exit 0).
- `nightly-tier.log`: the `nightly` nextest profile (`cargo nextest run --workspace --cargo-profile release --profile nightly --run-ignored only`). 31 tests run: 18 passed, 10 failed, 3 timed out (exit 100).

The logs do not record the command lines. The ones above are the profiles' documented invocations, and the logs' own lines say which profile ran.

**One change from the original files:** the absolute path of the local working directory was replaced with
`<workdir>` throughout (for example `<workdir>/wt-fa-audit/crates/...` and `<workdir>/fa-data/header.440`).
Nothing else was changed. The original files had no carriage-return progress output to strip.

`ci/nightly-known-failures.toml` was updated from `nightly-tier.log` on 2026-12-06.
