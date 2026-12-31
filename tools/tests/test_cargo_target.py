# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Tests for the cargo target-directory lookup (``cargo_target.py``).

# Verifies: STD-009
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest

import cargo_target

MANIFEST = '[package]\nname = "probe"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n'


def _crate(tmp_path: Path) -> Path:
    root = tmp_path / "ws"
    (root / "src").mkdir(parents=True)
    (root / "Cargo.toml").write_text(MANIFEST, encoding="utf-8")
    (root / "src" / "lib.rs").write_text("", encoding="utf-8")
    return root


def _answer(stdout: str, code: int = 0) -> object:
    def run(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(argv, code, stdout, "")

    return run


def test_env_wins_without_calling_cargo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    def fail(*_: object, **__: object) -> None:
        raise AssertionError("cargo must not run when CARGO_TARGET_DIR is set")

    monkeypatch.setattr(subprocess, "run", fail)
    env = {"CARGO_TARGET_DIR": str(tmp_path / "t")}
    assert cargo_target.target_dir(tmp_path, env) == tmp_path / "t"


def test_relative_env_is_taken_from_the_root(tmp_path: Path) -> None:
    assert cargo_target.target_dir(tmp_path, {"CARGO_TARGET_DIR": "out"}) == tmp_path / "out"


def test_empty_env_counts_as_unset(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(subprocess, "run", _answer(json.dumps({"target_directory": "/x/t"})))
    assert cargo_target.target_dir(tmp_path, {"CARGO_TARGET_DIR": ""}) == Path("/x/t")


@pytest.mark.parametrize(
    ("stdout", "code"),
    [("{}", 0), ("not json", 0), ('{"target_directory": ""}', 0), ("[]", 0), ("", 101)],
)
def test_metadata_failures_fall_back_to_repo_target(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, stdout: str, code: int
) -> None:
    monkeypatch.setattr(subprocess, "run", _answer(stdout, code))
    assert cargo_target.target_dir(tmp_path, {}) == tmp_path / "target"


def test_missing_cargo_falls_back_to_repo_target(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def missing(argv: list[str], **_: object) -> None:
        raise FileNotFoundError(argv[0])

    monkeypatch.setattr(subprocess, "run", missing)
    assert cargo_target.target_dir(tmp_path, {}) == tmp_path / "target"


@pytest.mark.skipif(shutil.which("cargo") is None, reason="cargo not on PATH")
def test_real_cargo_default_and_config_file(tmp_path: Path) -> None:
    root = _crate(tmp_path)
    env = {k: v for k, v in os.environ.items() if k != "CARGO_TARGET_DIR"}
    assert cargo_target.target_dir(root, env).resolve() == (root / "target").resolve()
    configured = tmp_path / "configured"
    (root / ".cargo").mkdir()
    (root / ".cargo" / "config.toml").write_text(
        f"[build]\ntarget-dir = {json.dumps(str(configured))}\n", encoding="utf-8"
    )
    assert cargo_target.target_dir(root, env).resolve() == configured.resolve()


def test_main_prints_the_directory(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tmp_path / "t"))
    assert cargo_target.main([str(tmp_path)]) == 0
    assert capsys.readouterr().out.strip() == str(tmp_path / "t")
