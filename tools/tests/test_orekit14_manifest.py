# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""The orekit14 MANIFEST.json writer and its workflow wiring (CI-003, ORK-004; O0)."""

from __future__ import annotations

import json
import re
import shutil
from pathlib import Path

import pytest
import yaml

from oracles import common, orekit14_manifest

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "ci" / "corpus" / "orekit14" / "orekit14-smoke.csv"
WORKFLOW = ROOT / ".github" / "workflows" / "oracles.yml"
DRIVER = ROOT / "tools" / "oracles" / "run_oracles.sh"


def copy_corpus(tmp_path: Path, edit: tuple[str, str] | None = None) -> Path:
    out = tmp_path / "out"
    out.mkdir()
    target = out / CORPUS.name
    shutil.copyfile(CORPUS, target)
    if edit is not None:
        old, new = edit
        text = target.read_text(encoding="utf-8")
        assert old in text
        target.write_text(text.replace(old, new, 1), encoding="utf-8")
    return out


# Verifies: CI-003, ORK-004
def test_manifest_from_the_committed_corpus_is_valid(tmp_path: Path) -> None:
    out = copy_corpus(tmp_path)
    status = orekit14_manifest.main([str(out), "--wall-clock-s", "1.5", "--command", "test"])
    assert status == 0
    assert common.validate_manifest(out) == []
    doc = json.loads((out / common.MANIFEST_NAME).read_text(encoding="utf-8"))
    (e,) = doc["entries"]
    fields, inputs = orekit14_manifest.header_fields(CORPUS)
    assert e["file"] == CORPUS.name
    assert e["runner_sha"] == fields["runner-commit"]
    assert e["image_digest"] == fields["image-digest"]
    assert e["input_sha256"] == inputs
    assert sorted(inputs) == ["usno-finals2000A.all", "usno-tai-utc.dat"]
    assert e["version"] == "14.0"
    assert e["scenario"] == "orekit14-smoke"


# Verifies: CI-003
@pytest.mark.parametrize(
    "edit",
    [
        ("# family: smoke", "# family: nosuch"),
        ("# family: smoke", "# family: smoke\n# family: smoke"),
        ("# family: smoke\n", ""),
        ("# image-digest: ", "# image-dígest: "),
        ("# image-digest: sha256:", "# image-digest: sha512:"),
        ("# java: ", "# java "),
        ("# java: 21", "# java: x21"),
        ("sha256 3524e1ae", "sha3 3524e1ae"),
        ("sha256 3524e1ae", "sha256 3524E1AE"),
        ("# input: usno-tai-utc.dat", "# input: ../etc/passwd"),
        ("# input: usno-tai-utc.dat", "# input: other.dat"),
        (
            "# input: usno-tai-utc.dat",
            "# input: usno-tai-utc.dat sha256 " + "0" * 64 + "\n# input: usno-tai-utc.dat",
        ),
        # REUSE-IgnoreStart
        (
            "# SPDX-License-Identifier: Apache-2.0",
            "# SPDX-License-Identifier: Apache-2.0\n# SPDX-License-Identifier: GPL-3.0-only",
        ),
        ("# SPDX-License-Identifier: Apache-2.0", "# SPDX-License-Identifier: MIT"),
        # REUSE-IgnoreEnd
        ("# orekit: 14.0 commit 884e7fdd", "# orekit: 14.0-dirty commit 884e7fdd"),
    ],
)
def test_manifest_refuses_a_malformed_header(tmp_path: Path, edit: tuple[str, str]) -> None:
    out = copy_corpus(tmp_path, edit)
    status = orekit14_manifest.main([str(out), "--wall-clock-s", "1", "--command", "test"])
    assert status == 1
    assert not (out / common.MANIFEST_NAME).exists()


# Verifies: CI-003
@pytest.mark.parametrize(
    ("key", "value"),
    [
        ("runner-commit", "{}-dirty"),
        ("runner-commit", "{}-DIRTY"),
        ("runner-commit", "HEAD"),
        ("runner-commit", "unset"),
        ("image-digest", "unset"),
        ("image-digest", "UNSET"),
        ("image-digest", "latest"),
        ("java", ""),
        ("runner-commit", "{}0"),  # 41 hex digits
        ("runner-commit", "<drop-last>"),  # 39 hex digits
        ("image-digest", "{}0"),  # 65 hex digits
        ("tool", "FerroAstro orekit14 corpus runner"),
        ("tool", "{} (fork)"),
        ("family", "Smoke"),
    ],
)
def test_manifest_refuses_a_bad_identity(tmp_path: Path, key: str, value: str) -> None:
    fields, _ = orekit14_manifest.header_fields(CORPUS)
    old = f"# {key}: {fields[key]}"
    if value == "<drop-last>":
        new = f"# {key}: {fields[key][:-1]}"
    else:
        new = f"# {key}: {value.format(fields[key])}"
    out = copy_corpus(tmp_path, (old, new))
    assert orekit14_manifest.main([str(out), "--wall-clock-s", "1", "--command", "t"]) == 1


# Verifies: CI-003
def test_manifest_refuses_a_file_name_that_does_not_match_its_family(tmp_path: Path) -> None:
    out = tmp_path / "out"
    out.mkdir()
    shutil.copyfile(CORPUS, out / "orekit14-other.csv")
    assert orekit14_manifest.main([str(out), "--wall-clock-s", "1", "--command", "t"]) == 1
    assert not (out / common.MANIFEST_NAME).exists()


# Verifies: CI-003
def test_family_value_is_checked_before_the_family_table(tmp_path: Path) -> None:
    out = copy_corpus(tmp_path, ("# family: smoke", "# family: Smoke"))
    with pytest.raises(common.SetupError, match="header family is 'Smoke'"):
        orekit14_manifest.header_fields(out / CORPUS.name)


# Verifies: CI-003
def test_manifest_refuses_a_short_image_digest(tmp_path: Path) -> None:
    fields, _ = orekit14_manifest.header_fields(CORPUS)
    old = f"# image-digest: {fields['image-digest']}"
    out = copy_corpus(tmp_path, (old, old[:-1]))
    assert orekit14_manifest.main([str(out), "--wall-clock-s", "1", "--command", "t"]) == 1


# Verifies: ORK-004
def test_every_corpus_family_has_manifest_metadata() -> None:
    # every family has a committed corpus and every committed corpus has metadata
    families = {p.stem.removeprefix("orekit14-") for p in CORPUS.parent.glob("orekit14-*.csv")}
    assert families == set(orekit14_manifest.FAMILIES)
    assert set(orekit14_manifest.FAMILIES) == set(orekit14_manifest.FAMILY_INPUTS)
    input_free = {f for f, inputs in orekit14_manifest.FAMILY_INPUTS.items() if not inputs}
    assert input_free == set(orekit14_manifest.GENERATED_INPUTS)


# Verifies: ORK-004, CI-004
def test_oracles_workflow_regenerates_and_compares_the_corpus() -> None:
    doc = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
    on = doc.get("on", doc.get(True))
    assert set(on) == {"workflow_dispatch"}, "the corpus is regenerated by manual dispatch only"
    assert "orekit14" in on["workflow_dispatch"]["inputs"]["oracle"]["options"]
    steps = [
        s for s in doc["jobs"]["oracles"]["steps"] if "orekit14 out/orekit14/" in s.get("run", "")
    ]
    assert len(steps) == 1
    assert "tools/oracles/run_oracles.sh orekit14 out/orekit14/corpus" in steps[0]["run"]
    # Opt-in only: the dated USNO snapshots can stop being fetchable, and a failed fetch must
    # never break `all` for every other oracle (founder decision 2026-12-24).
    assert steps[0]["if"] == "env.ORACLE == 'orekit14'"
    check = "\n".join(s.get("run", "") for s in doc["jobs"]["check"]["steps"])
    # this step generates the families that read the USNO inputs, and only those
    families = sorted(
        f"orekit14-{f}.csv" for f, inputs in orekit14_manifest.FAMILY_INPUTS.items() if inputs
    )
    compare = re.search(r"compare_goldens ../candidate/orekit14/corpus \\\s+(\S+) ([^|]+)", check)
    assert compare is not None
    assert compare.group(1) == "../ci/corpus/orekit14"
    assert compare.group(2).split() == families
    assert "orekit14)" in DRIVER.read_text(encoding="utf-8")


# Verifies: ORK-004, CI-004
def test_input_free_refsys_corpora_run_under_all_and_are_compared() -> None:
    doc = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
    on = doc.get("on", doc.get(True))
    assert "orekit14-refsys" in on["workflow_dispatch"]["inputs"]["oracle"]["options"]
    steps = [
        s for s in doc["jobs"]["oracles"]["steps"] if "orekit14-refsys out/" in s.get("run", "")
    ]
    assert len(steps) == 1
    assert (
        "tools/oracles/run_oracles.sh orekit14-refsys out/orekit14-refsys/corpus" in steps[0]["run"]
    )
    # These families read no data, so they belong in `all` (unlike the USNO-based smoke family).
    assert steps[0]["if"] == "env.ORACLE == 'all' || env.ORACLE == 'orekit14-refsys'"
    check = "\n".join(s.get("run", "") for s in doc["jobs"]["check"]["steps"])
    compare = re.search(
        r"compare_goldens ../candidate/orekit14-refsys/corpus \\\s+(\S+) ([^|]+)", check
    )
    assert compare is not None
    assert compare.group(1) == "../ci/corpus/orekit14"
    want = sorted(
        f"orekit14-{f}.csv" for f, inputs in orekit14_manifest.FAMILY_INPUTS.items() if not inputs
    )
    assert compare.group(2).split() == want
    assert "orekit14-refsys)" in DRIVER.read_text(encoding="utf-8")


def input_free_header(tmp_path: Path, family: str, input_lines: str) -> Path:
    """A copy of the smoke corpus relabelled as an input-free family, with ``input_lines``."""
    text = CORPUS.read_text(encoding="utf-8")
    text = text.replace("# family: smoke\n", f"# family: {family}\n", 1)
    text = re.sub(r"(# input: [^\n]*\n)+", lambda _: input_lines, text, count=1)
    path = tmp_path / f"orekit14-{family}.csv"
    path.write_text(text, encoding="utf-8")
    return path


# Verifies: ORK-004
def test_input_free_family_header_builds_its_entry(tmp_path: Path) -> None:
    path = input_free_header(tmp_path, "time-offset", "# input: none\n")
    fields, inputs = orekit14_manifest.header_fields(path)
    assert fields["family"] == "time-offset"
    assert inputs == {}
    entry = orekit14_manifest.entry(path, 1.0, "test")
    assert entry.input_sha256 == {
        "RefsysTime.java": common.sha256_file(orekit14_manifest.RUNNER_DIR / "RefsysTime.java")
    }


# Verifies: ORK-004
@pytest.mark.parametrize(
    ("input_lines", "message"),
    [
        ("# input: none\n# input: x.dat sha256 " + "0" * 64 + "\n", "together with input lines"),
        ("", "needs 'input: none'"),
        ("# input: none\n# input: none\n", "'input: none' repeated"),
    ],
)
def test_input_free_family_header_is_strict(tmp_path: Path, input_lines: str, message: str) -> None:
    path = input_free_header(tmp_path, "date-components", input_lines)
    with pytest.raises(common.SetupError, match=message):
        orekit14_manifest.header_fields(path)


# Verifies: ORK-004
def test_a_family_with_inputs_cannot_claim_input_none(tmp_path: Path) -> None:
    text = CORPUS.read_text(encoding="utf-8")
    text = re.sub(r"(# input: [^\n]*\n)+", lambda _: "# input: none\n", text, count=1)
    path = tmp_path / CORPUS.name
    path.write_text(text, encoding="utf-8")
    with pytest.raises(common.SetupError, match="are not the family's"):
        orekit14_manifest.header_fields(path)
