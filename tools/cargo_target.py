# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Locate the workspace's cargo target directory, wherever the build actually goes.

A build may be redirected out of the tree by ``CARGO_TARGET_DIR`` or by ``[build] target-dir``
in a (possibly untracked) ``.cargo/config.toml``, so a tool that reads build output, or keeps its
scratch files next to it, must not assume ``<repo>/target``. The lookup order is:

1. ``CARGO_TARGET_DIR``, when set and non-empty (a relative value is taken relative to the
   workspace root, where the tools run cargo); an empty value counts as unset and is removed
   from the environment cargo sees (cargo itself rejects an empty one);
2. ``target_directory`` from ``cargo metadata --format-version 1 --no-deps`` run in the workspace
   root (this sees every cargo config file and the environment, exactly as a build would);
3. ``<root>/target``, when cargo is missing or the call fails.

With no redirection all three give ``<root>/target``, so CI is unchanged.

Usage: ``python cargo_target.py [ROOT]`` prints the directory (shell scripts call it this way).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from collections.abc import Mapping
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
#: Seconds to wait for ``cargo metadata`` before falling back to ``<root>/target``.
METADATA_TIMEOUT = 120


def _from_metadata(root: Path, env: Mapping[str, str]) -> Path | None:
    """``target_directory`` reported by ``cargo metadata`` in ``root``, or None on any failure."""
    try:
        proc = subprocess.run(  # noqa: S603 - fixed argv, no shell
            [  # noqa: S607 - cargo is resolved from PATH like every other gate
                "cargo",
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--manifest-path",
                str(root / "Cargo.toml"),
            ],
            cwd=root,
            env=dict(env),
            capture_output=True,
            text=True,
            check=False,
            timeout=METADATA_TIMEOUT,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if proc.returncode != 0:
        return None
    try:
        target = json.loads(proc.stdout)["target_directory"]
    except (ValueError, KeyError, TypeError):
        return None
    return Path(target) if isinstance(target, str) and target else None


def target_dir(root: Path = ROOT, env: Mapping[str, str] | None = None) -> Path:
    """Return the cargo target directory of the workspace at ``root`` (see the module docstring).

    ``env`` (default: the process environment) is both read and passed to cargo.
    """
    environ = os.environ if env is None else env
    if override := environ.get("CARGO_TARGET_DIR"):
        path = Path(override)
        return path if path.is_absolute() else root / path
    cargo_env = {k: v for k, v in environ.items() if k != "CARGO_TARGET_DIR"}
    return _from_metadata(root, cargo_env) or root / "target"


def main(argv: list[str] | None = None) -> int:
    """Print the target directory of the workspace given as the only argument (default: ours)."""
    args = sys.argv[1:] if argv is None else argv
    root = Path(args[0]).resolve() if args else ROOT
    print(target_dir(root))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
