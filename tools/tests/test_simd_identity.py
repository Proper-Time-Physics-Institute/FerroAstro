# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Unit tests of the WP26 P7 identity tool's verdict (no builds run here).

# Verifies: NUM-021, TST-005
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

import pytest

import simd_identity as si


def _r(name: str, digest: str) -> si.Result:
    return si.Result(name, digest, 1.0, "")


def test_identical_required_digests_pass() -> None:
    ok, lines = si.verdict([_r("scalar", "aa"), _r("simd", "aa")])
    assert ok
    assert any("IDENTICAL" in line for line in lines)


def test_a_differing_simd_digest_fails() -> None:
    ok, _ = si.verdict([_r("scalar", "aa"), _r("simd", "ab")])
    assert not ok


def test_a_missing_required_variant_fails() -> None:
    ok, _ = si.verdict([_r("scalar", "aa")])
    assert not ok


def test_the_native_build_is_reported_not_required() -> None:
    ok, lines = si.verdict([_r("scalar", "aa"), _r("simd", "aa"), _r("simd-native", "bb")])
    assert ok
    assert "reported simd-native: DIFFERENT" in lines


def test_variants_add_the_native_build_on_request(tmp_path: Path) -> None:
    assert [v.name for v in si.variants(False, tmp_path)] == ["scalar", "simd"]
    native = si.variants(True, tmp_path)[-1]
    assert native.name == "simd-native"
    assert "target-cpu=native" in native.rustflags
    assert native.target_dir == tmp_path / "wp26-native"


def _no_cargo(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
    raise FileNotFoundError(argv[0])


def test_native_build_goes_under_cargo_target_dir(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tmp_path / "elsewhere"))
    monkeypatch.setattr(subprocess, "run", _no_cargo)
    assert si.variants(True)[-1].target_dir == tmp_path / "elsewhere" / "wp26-native"


def test_native_build_goes_under_config_file_target_dir(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # A `[build] target-dir` in .cargo/config.toml is visible only through cargo metadata.
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    configured = tmp_path / "configured"

    def metadata(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        assert argv[:2] == ["cargo", "metadata"]
        return subprocess.CompletedProcess(
            argv, 0, json.dumps({"target_directory": str(configured)}), ""
        )

    monkeypatch.setattr(subprocess, "run", metadata)
    assert si.variants(True)[-1].target_dir == configured / "wp26-native"


def test_native_build_defaults_to_repo_target(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    monkeypatch.setattr(subprocess, "run", _no_cargo)
    assert si.variants(True)[-1].target_dir == si.ROOT / "target" / "wp26-native"
