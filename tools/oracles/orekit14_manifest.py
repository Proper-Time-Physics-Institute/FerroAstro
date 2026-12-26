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
import re
import sys
from collections.abc import Sequence
from pathlib import Path

from oracles import common

ROOT = Path(__file__).resolve().parents[2]
RUNNER_DIR = ROOT / "ci" / "oracles" / "orekit14"

#: Per corpus family: (units, frame, time scale) of its rows (CI-003 fields).
FAMILIES: dict[str, tuple[str, str, str]] = {
    "smoke": ("s, rad, m", "GCRF, ITRF (IERS 2010, simple EOP)", "UTC, TAI, TT, UT1"),
    "time-offset": ("s, attoseconds", "none", "none (scale-free durations)"),
    "date-components": ("days", "none", "none (calendar dates)"),
}

#: Per corpus family: the exact set of input file names its header must name.
FAMILY_INPUTS: dict[str, frozenset[str]] = {
    "smoke": frozenset({"usno-tai-utc.dat", "usno-finals2000A.all"}),
    "time-offset": frozenset(),
    "date-components": frozenset(),
}

#: Per input-free family: the runner source file that defines its inputs. Its SHA-256 stands in
#: the manifest's ``input_sha256`` (CI-003 requires the field non-empty), since the inputs are a
#: fixed list and seeded draws written in that file.
GENERATED_INPUTS: dict[str, str] = {
    "time-offset": "RefsysTime.java",
    "date-components": "RefsysTime.java",
}

#: The REUSE lines every corpus file starts with, exactly.
# REUSE-IgnoreStart
SPDX_LINES = (
    "# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute",
    "# SPDX-License-Identifier: Apache-2.0",
)
# REUSE-IgnoreEnd

#: The exact form of each identity field the runner writes.
FIELD_FORMS: dict[str, re.Pattern[str]] = {
    "tool": re.compile(re.escape("FerroAstro orekit14 corpus runner (ci/oracles/orekit14)")),
    "family": re.compile(r"[a-z][a-z0-9-]*"),
    "orekit": re.compile(r"[0-9]+\.[0-9]+(?:\.[0-9]+)? commit [0-9a-f]{40}"),
    "hipparchus": re.compile(r"[0-9]+\.[0-9]+(?:\.[0-9]+)? commit [0-9a-f]{40}"),
    "java": re.compile(r"[0-9]+(?:\.[0-9]+)*\+[0-9]+(?:-LTS)?"),
    "runner-commit": re.compile(r"[0-9a-f]{40}"),
    "image-digest": re.compile(r"sha256:[0-9a-f]{64}"),
}

_INPUT = re.compile(r"([A-Za-z0-9][A-Za-z0-9._-]*) sha256 ([0-9a-f]{64})")


def _read_line(path: Path, raw: str, fields: dict[str, str], inputs: dict[str, str]) -> None:
    """Add one ``# key: value`` header line to ``fields`` or ``inputs``, or refuse it."""
    key, sep, value = raw[1:].strip().partition(":")
    key, value = key.strip(), value.strip()
    if not sep:
        raise common.SetupError(f"{path.name}: header line without a key {raw!r}")
    if key == "input":
        if value == "none":
            if "none" in fields:
                raise common.SetupError(f"{path.name}: 'input: none' repeated")
            fields["none"] = value
            return
        m = _INPUT.fullmatch(value)
        if m is None:
            raise common.SetupError(f"{path.name}: malformed input line {raw!r}")
        if m.group(1) in inputs:
            raise common.SetupError(f"{path.name}: input {m.group(1)!r} named twice")
        inputs[m.group(1)] = m.group(2)
        return
    form = FIELD_FORMS.get(key)
    if form is None:
        raise common.SetupError(f"{path.name}: unknown header key {key!r}")
    if key in fields:
        raise common.SetupError(f"{path.name}: header key {key!r} repeated")
    if not form.fullmatch(value):
        raise common.SetupError(f"{path.name}: header {key} is {value!r}")
    fields[key] = value


def header_fields(path: Path) -> tuple[dict[str, str], dict[str, str]]:
    """Return ``(fields, inputs)`` from the ``#`` header of one corpus file.

    ``fields`` maps each identity line's key (the keys of :data:`FIELD_FORMS`) to its value;
    ``inputs`` maps each ``# input: NAME sha256 HEX`` line's file name to its hash. Anything
    else is a :class:`common.SetupError`, because such a run cannot produce a valid manifest:
    REUSE lines other than :data:`SPDX_LINES`, an unknown, repeated, missing or malformed
    identity line (so an ``unset`` or ``-dirty`` value in any case), a malformed or repeated
    input line, or an input set other than the family's :data:`FAMILY_INPUTS`.
    """
    header = []
    for raw in path.read_text(encoding="utf-8").splitlines():
        if not raw.startswith("#"):
            break
        header.append(raw)
    if tuple(header[: len(SPDX_LINES)]) != SPDX_LINES:
        raise common.SetupError(f"{path.name}: header does not start with the REUSE lines")
    fields: dict[str, str] = {}
    inputs: dict[str, str] = {}
    for raw in header[len(SPDX_LINES) :]:
        _read_line(path, raw, fields, inputs)
    no_inputs = fields.pop("none", None) is not None
    if no_inputs and inputs:
        raise common.SetupError(f"{path.name}: 'input: none' together with input lines")
    missing = [k for k in FIELD_FORMS if k not in fields]
    if missing:
        raise common.SetupError(f"{path.name}: header has no {', '.join(missing)} line")
    want = FAMILY_INPUTS.get(fields["family"])
    if want is None:
        raise common.SetupError(f"{path.name}: unknown corpus family {fields['family']!r}")
    if not want and not no_inputs:
        raise common.SetupError(f"{path.name}: a family without inputs needs 'input: none'")
    if set(inputs) != want:
        raise common.SetupError(
            f"{path.name}: inputs {sorted(inputs)} are not the family's {sorted(want)}"
        )
    return fields, inputs


def entry(path: Path, wall_clock_s: float, command: str) -> common.ManifestEntry:
    """Build the manifest entry of one corpus file from its header."""
    fields, inputs = header_fields(path)
    family = fields["family"]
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
        input_sha256=inputs
        or {
            GENERATED_INPUTS[family]: common.sha256_file(RUNNER_DIR / GENERATED_INPUTS[family])
        },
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
