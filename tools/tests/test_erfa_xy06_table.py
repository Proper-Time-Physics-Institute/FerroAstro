# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
# Verifies: DEP-009, PHY-024
"""Checks for the xy06 series-table extractor on a synthetic C fixture (no ERFA file needed)."""

from __future__ import annotations

import hashlib
import importlib.util
import struct
import sys
from pathlib import Path
from types import ModuleType

import pytest

TOOLS = Path(__file__).resolve().parent.parent

# A synthetic stand-in for xy06.c with short tables; the numbers are fixture text only.
FIXTURE = """\
/*
**  Copyright (C) 2013-2023, NumFOCUS Foundation.
**  Derived, with permission, from the SOFA library.  See notes at end of file.
*/
{
   enum { MAXPT = 5 };

   static const double xyp[2][MAXPT+1] = {

      {    -0.016617,
         2004.191898,
           -0.4297829,
           .25,
            2,
            0.0000059285
      },
      {    -0.006951,
           -0.025896,
          -22.4072747,
            0.00190059,
            0.001112526,
            1.358e-7
      }
   };

   static const int mfals[][5] = {

   /* 1-2 */
      {  0,   0,   0,   0,   1 },
      {  0,   0,   2,  -2,   2 }
   };

   static const int NFLS = (int) (sizeof mfals / sizeof (int) / 5);

   static const int mfapl[][14] = {

   /* 1-1 */
      {  0,  0,  0,  0,  0,  0,  0,  8,-16,  4,  5,  0,  0,  0 }
   };

   static const int nc[] = {

   /* 1-3 */
       1,     3,
       4
   };

   static const double a[] = {

   /* 1-5 */
         -6844318.44,     9205236.26,1328.67,
       -0.02,  -0.02
   };

   static const int jaxy[] = {0,1,0,1};
   static const int jasc[] = {0,1,1,0};
   static const int japt[] = {0,0,0,5};
}
/*----------------------------------------------------------------------
**  Copyright (C) 2013-2023, NumFOCUS Foundation.
**  All rights reserved.
**
**  POSSIBILITY OF SUCH DAMAGE.
*/
"""

COUNTS = {"mfals": 2, "mfapl": 1, "a": 5, "usage": 4}


def load() -> ModuleType:
    spec = importlib.util.spec_from_file_location("erfa_xy06_table", TOOLS / "erfa_xy06_table.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


# Verifies: DEP-009
def test_tables_are_copied_verbatim_in_source_order() -> None:
    mod = load()
    t = mod.extract(FIXTURE, COUNTS)
    assert t.xyp[0] == ["-0.016617", "2004.191898", "-0.4297829", ".25", "2", "0.0000059285"]
    assert t.xyp[1][5] == "1.358e-7"
    assert t.mfals == [["0", "0", "0", "0", "1"], ["0", "0", "2", "-2", "2"]]
    assert t.mfapl[0][7:11] == ["8", "-16", "4", "5"]
    assert t.nc == ["1", "3", "4"]
    assert t.a == ["-6844318.44", "9205236.26", "1328.67", "-0.02", "-0.02"]
    assert t.usage == {
        "jaxy": ["0", "1", "0", "1"],
        "jasc": ["0", "1", "1", "0"],
        "japt": ["0", "0", "0", "5"],
    }


# Verifies: DEP-009
def test_wrong_counts_shapes_or_values_are_refused() -> None:
    mod = load()
    with pytest.raises(ValueError, match="expected 4755 values in a"):
        mod.extract(FIXTURE)
    with pytest.raises(ValueError, match="expected 653 values in mfals"):
        mod.extract(FIXTURE, {**COUNTS, "mfals": 653})
    with pytest.raises(ValueError, match="expected 6 values in a"):
        mod.extract(FIXTURE, {**COUNTS, "a": 6})
    bad = FIXTURE.replace("{  0,   0,   2,  -2,   2 }", "{  0,   0,   2,  -2 }")
    with pytest.raises(ValueError, match="mfals row 1: expected 5 fields"):
        mod.extract(bad, COUNTS)
    bad = FIXTURE.replace("1328.67", "x")
    with pytest.raises(ValueError, match="unexpected literal"):
        mod.extract(bad, COUNTS)
    bad = FIXTURE.replace("8,-16,", "8,-160,")
    with pytest.raises(ValueError, match="i8"):
        mod.extract(bad, COUNTS)
    bad = FIXTURE.replace("1,     3,", "1,     5,")
    with pytest.raises(ValueError, match="never decrease"):
        mod.extract(bad, COUNTS)
    bad = FIXTURE.replace("       4\n", "       9\n")
    with pytest.raises(ValueError, match="beyond the amplitude table"):
        mod.extract(bad, COUNTS)
    bad = FIXTURE.replace("{0,0,0,5}", "{0,0,0,6}")
    with pytest.raises(ValueError, match="japt: a value is outside"):
        mod.extract(bad, COUNTS)
    bad = FIXTURE.replace("{  0,   0,   0,   0,   1 },", "")
    with pytest.raises(ValueError, match="expected 2 values in mfals"):
        mod.extract(bad, COUNTS)


# Verifies: DEP-009
def test_c_literals_become_rust_literals_with_the_same_value() -> None:
    mod = load()
    cases = {".25": "0.25", "2": "2.0", "1.358e-7": "1.358e-7", "-0.02": "-0.02", "+3.": "3.0"}
    for c, rust in cases.items():
        assert mod.rust_float(c) == rust
        assert float(rust) == float(c)


# Verifies: DEP-009, PHY-024
def test_checksum_follows_the_documented_byte_layout() -> None:
    mod = load()
    t = mod.extract(FIXTURE, COUNTS)
    want = bytearray()
    for row in t.xyp:
        want += b"".join(struct.pack("<d", float(c)) for c in row)
    for row in t.mfals + t.mfapl:
        want += b"".join(struct.pack("<q", int(m)) for m in row)
    want += b"".join(struct.pack("<q", int(p)) for p in t.nc)
    want += b"".join(struct.pack("<d", float(c)) for c in t.a)
    for name in ("jaxy", "jasc", "japt"):
        want += b"".join(struct.pack("<q", int(u)) for u in t.usage[name])
    assert mod.checksum(t) == mod.fnv1a64(bytes(want))


# Verifies: DEP-009
def test_output_carries_sha_tables_checksum_and_licence(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    mod = load()
    monkeypatch.setattr(mod, "COUNTS", COUNTS)
    src = tmp_path / "xy06.c"
    src.write_text(FIXTURE, encoding="utf-8")
    sha = hashlib.sha256(FIXTURE.encode()).hexdigest()
    assert mod.main([str(src), "--expect-sha256", "0" * 64]) == 1
    assert capsys.readouterr().out == ""
    assert mod.main([str(src), "--expect-sha256", sha]) == 0
    out = capsys.readouterr().out
    assert sha in out
    assert "pub(crate) static XYP: [[f64; 6]; 2] = [" in out
    assert "    [-0.016617, 2004.191898, -0.4297829, 0.25, 2.0, 0.0000059285],\n" in out
    assert "pub(crate) static MFALS: [[i8; 5]; 2] = [" in out
    assert "pub(crate) static MFAPL: [[i8; 14]; 1] = [" in out
    assert "    [0, 0, 0, 0, 0, 0, 0, 8, -16, 4, 5, 0, 0, 0],\n" in out
    assert "pub(crate) static NC: [u16; 3] = [\n    1, 3, 4,\n" in out
    assert "pub(crate) static A: [f64; 5] = [" in out
    assert "    -6844318.44, 9205236.26, 1328.67, -0.02, -0.02,\n" in out
    assert "pub(crate) static JAPT: [u8; 4] = [0, 0, 0, 5];" in out
    assert "XY06_FNV1A64: u64 = 0x" in out
    assert out.rstrip().endswith("// POSSIBILITY OF SUCH DAMAGE.")
