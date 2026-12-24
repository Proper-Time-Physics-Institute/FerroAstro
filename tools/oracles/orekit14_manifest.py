# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Write the CI-003 MANIFEST.json for an orekit14 corpus run (OREKIT-PORT-PLAN.md O0, ORK-004).

The orekit14 image runs a Java corpus runner (``ci/oracles/orekit14/CorpusRunner.java``), not one
of the Python runners that write their own manifest. The runner writes its provenance into each
output's ``#`` header instead: the Orekit and Hipparchus versions and commits, the JDK, the runner
commit, the image digest and the SHA-256 of every input. After the container exits,
``tools/oracles/run_oracles.sh orekit14`` calls this module on the host to turn those headers
into the same MANIFEST.json the other oracles write, so the ``oracles`` workflow's ``check`` job
validates every output directory the same way. Nothing here re-computes an Orekit value.

Usage (host side)::

    uv run python -m oracles.orekit14_manifest OUT_DIR --wall-clock-s SECONDS --command TEXT
"""

from __future__ import annotations

import argparse
import sys
from collections.abc import Sequence
from pathlib import Path

from oracles import common

ROOT = Path(__file__).resolve().parents[2]
RUNNER_DIR = ROOT / "ci" / "oracles" / "orekit14"

#: Per corpus family: (units, frame, time scale) of its rows (CI-003 fields).
FAMILIES: dict[str, tuple[str, str, str]] = {
    "smoke": ("s, rad, m", "GCRF, ITRF (IERS 2010, simple EOP)", "UTC, TAI, TT, UT1"),
}


def header_fields(path: Path) -> tuple[dict[str, str], dict[str, str]]:
    """Return ``(fields, inputs)`` from the ``#`` header of one corpus file.

    ``fields`` maps each ``# key: value`` line's key to its value (the REUSE lines excluded);
    ``inputs`` maps each ``# input: NAME sha256 HEX`` line's file name to its hash. A repeated
    key, a malformed input line, an ``unset`` value or a ``-dirty`` runner commit is a
    :class:`common.SetupError`: such a run cannot produce a valid manifest.
    """
    fields: dict[str, str] = {}
    inputs: dict[str, str] = {}
    for raw in path.read_text(encoding="utf-8").splitlines():
        if not raw.startswith("#"):
            break
        key, sep, value = raw[1:].strip().partition(":")
        if not sep or key.startswith("SPDX-"):
            continue
        key, value = key.strip(), value.strip()
        if key == "input":
            parts = value.split()
            if len(parts) != 3 or parts[1] != "sha256" or len(parts[2]) != 64:
                raise common.SetupError(f"{path.name}: malformed input line {raw!r}")
            name, _, digest = parts
            inputs[name] = digest
            continue
        if key in fields:
            raise common.SetupError(f"{path.name}: header key {key!r} repeated")
        if not value or value == "unset" or value.endswith("-dirty"):
            raise common.SetupError(f"{path.name}: header {key} is {value!r}")
        fields[key] = value
    for need in ("family", "orekit", "hipparchus", "java", "runner-commit", "image-digest"):
        if need not in fields:
            raise common.SetupError(f"{path.name}: header has no {need!r} line")
    if not inputs:
        raise common.SetupError(f"{path.name}: header names no input")
    return fields, inputs


def entry(path: Path, wall_clock_s: float, command: str) -> common.ManifestEntry:
    """Build the manifest entry of one corpus file from its header."""
    fields, inputs = header_fields(path)
    family = fields["family"]
    if family not in FAMILIES:
        raise common.SetupError(f"{path.name}: unknown corpus family {family!r}")
    if path.name != f"orekit14-{family}.csv":
        raise common.SetupError(f"{path.name}: file name does not match family {family!r}")
    units, frame, time_scale = FAMILIES[family]
    return common.ManifestEntry(
        file=path.name,
        tool="orekit",
        version=fields["orekit"].split()[0],
        image_digest=fields["image-digest"],
        runner_sha=fields["runner-commit"],
        runner_sha256=common.sha256_files(sorted(RUNNER_DIR.glob("*.java"))),
        input_sha256=inputs,
        cpu=common.cpu_model(),
        wall_clock_s=wall_clock_s,
        output_sha256=common.sha256_file(path),
        units=units,
        frame=frame,
        time_scale=time_scale,
        scenario=f"orekit14-{family}",
        generated_utc=common.utc_now(),
        command=command,
        extra={"hipparchus": fields["hipparchus"], "java": fields["java"]},
    )


def main(argv: Sequence[str]) -> int:
    """Write ``OUT_DIR/MANIFEST.json`` for every ``orekit14-*.csv`` in ``OUT_DIR``."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("out_dir", type=Path)
    ap.add_argument("--wall-clock-s", type=float, required=True)
    ap.add_argument("--command", required=True)
    args = ap.parse_args(argv)
    files = sorted(args.out_dir.glob("orekit14-*.csv"))
    if not files:
        print(f"{args.out_dir}: no orekit14-*.csv output", file=sys.stderr)
        return 1
    try:
        entries = [entry(f, args.wall_clock_s, args.command) for f in files]
    except common.SetupError as e:
        print(f"orekit14 manifest: {e}", file=sys.stderr)
        return 1
    common.write_manifest(args.out_dir, entries)
    problems = common.validate_manifest(args.out_dir)
    for p in problems:
        print(p, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
