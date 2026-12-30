# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
# Verifies: DEP-009, PHY-024
"""Checks for the s06 series-table extractor on a synthetic C fixture (no ERFA file needed)."""

from __future__ import annotations

import hashlib
import importlib.util
import struct
import sys
from pathlib import Path
from types import ModuleType

import pytest

TOOLS = Path(__file__).resolve().parent.parent

# A synthetic stand-in for s06.c with short tables; the numbers are fixture text only.
FIXTURE = """\
/*
**  Copyright (C) 2013-2023, NumFOCUS Foundation.
**  Derived, with permission, from the SOFA library.  See notes at end of file.
*/
{
   static const double sp[] = {

   /* 1-6 */
          94.00e-6,
        3808.65e-6,
        -1.5,
         .25,
          2,
          15.62e-6
   };

   static const TERM s0[] = {

   /* 1-2 */
      {{ 0,  0,  0,  0,  1,  0,  0,  0}, -2640.73e-6,   0.39e-6 },
      {{ 0,  0,  1, -1,  1, -8, 12,  0},     0.24e-6,   0.12e-6 }
   };

   static const TERM s1[] = {
      {{ 0,  0,  0,  0,  2,  0,  0,  0},    -0.07e-6,   3.57e-6 }
   };

   static const TERM s2[] = {
      {{ 0,  1,  0,  0,  0,  0,  0,  0},    -6.38e-6,  -0.05e-6 }
   };

   static const TERM s3[] = {
      {{ 0,  0,  0,  0,  0,  8,-13, -1},     0.10e-6,  -0.05e-6 }
   };

   static const TERM s4[] = {

   /* 1-1 */
      {{ 0,  0,  0,  0,  1,  0,  0,  0},    -0.26e-6,  -0.01e-6 }
   };
}
/*----------------------------------------------------------------------
**  Copyright (C) 2013-2023, NumFOCUS Foundation.
**  All rights reserved.
**
**  POSSIBILITY OF SUCH DAMAGE.
*/
"""

ROWS = {"s0": 2, "s1": 1, "s2": 1, "s3": 1, "s4": 1}


def load() -> ModuleType:
    spec = importlib.util.spec_from_file_location("erfa_s06_table", TOOLS / "erfa_s06_table.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


# Verifies: DEP-009
def test_tables_are_copied_verbatim_in_source_order() -> None:
    mod = load()
    sp, terms = mod.extract(FIXTURE, rows=ROWS)
    assert sp == ["94.00e-6", "3808.65e-6", "-1.5", ".25", "2", "15.62e-6"]
    assert list(terms) == ["s0", "s1", "s2", "s3", "s4"]
    assert terms["s0"][0] == (["0", "0", "0", "0", "1", "0", "0", "0"], ["-2640.73e-6", "0.39e-6"])
    assert terms["s0"][1][0] == ["0", "0", "1", "-1", "1", "-8", "12", "0"]
    assert terms["s3"][0][0] == ["0", "0", "0", "0", "0", "8", "-13", "-1"]


# Verifies: DEP-009
def test_wrong_counts_or_shapes_are_refused() -> None:
    mod = load()
    with pytest.raises(ValueError, match="expected 33 rows in s0"):
        mod.extract(FIXTURE)
    with pytest.raises(ValueError, match="expected 7 values in sp"):
        mod.extract(FIXTURE, n_poly=7, rows=ROWS)
    bad = FIXTURE.replace("-6.38e-6,  -0.05e-6", "-6.38e-6")
    with pytest.raises(ValueError, match="fields"):
        mod.extract(bad, rows=ROWS)
    bad = FIXTURE.replace("-0.26e-6", "x")
    with pytest.raises(ValueError, match="unexpected literal"):
        mod.extract(bad, rows=ROWS)
    bad = FIXTURE.replace("-8, 12,", "-800, 12,")
    with pytest.raises(ValueError, match="i8"):
        mod.extract(bad, rows=ROWS)


# Verifies: DEP-009
def test_c_literals_become_rust_literals_with_the_same_value() -> None:
    mod = load()
    cases = {".25": "0.25", "2": "2.0", "94.00e-6": "94.00e-6", "-1.5": "-1.5", "+3.": "3.0"}
    for c, rust in cases.items():
        assert mod.rust_float(c) == rust
        assert float(rust) == float(c)


# Verifies: DEP-009, PHY-024
def test_checksum_follows_the_documented_byte_layout() -> None:
    mod = load()
    sp, terms = mod.extract(FIXTURE, rows=ROWS)
    want = bytearray(b"".join(struct.pack("<d", float(c)) for c in sp))
    for rows in terms.values():
        for mult, coeff in rows:
            want += b"".join(struct.pack("<q", int(m)) for m in mult)
            want += b"".join(struct.pack("<d", float(c)) for c in coeff)
    assert mod.checksum(sp, terms) == mod.fnv1a64(bytes(want))


# Verifies: DEP-009
def test_output_carries_sha_tables_checksum_and_licence(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    mod = load()
    monkeypatch.setattr(mod, "SERIES_ROWS", ROWS)
    src = tmp_path / "s06.c"
    src.write_text(FIXTURE, encoding="utf-8")
    sha = hashlib.sha256(FIXTURE.encode()).hexdigest()
    assert mod.main([str(src), "--expect-sha256", "0" * 64]) == 1
    assert capsys.readouterr().out == ""
    assert mod.main([str(src), "--expect-sha256", sha]) == 0
    out = capsys.readouterr().out
    assert sha in out
    assert "pub(crate) static SP: [f64; 6] = [" in out
    assert "    0.25,\n" in out
    assert "pub(crate) static S0: [([i8; 8], [f64; 2]); 2] = [" in out
    assert "    ([0, 0, 1, -1, 1, -8, 12, 0], [0.24e-6, 0.12e-6])," in out
    assert "pub(crate) static S4: [([i8; 8], [f64; 2]); 1] = [" in out
    assert "S06_FNV1A64: u64 = 0x" in out
    assert out.rstrip().endswith("// POSSIBILITY OF SUCH DAMAGE.")
