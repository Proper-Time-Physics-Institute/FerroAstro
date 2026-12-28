# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
# Verifies: DEP-009, PHY-024
"""Checks for the nut00a series-table extractor on a synthetic C fixture (no ERFA file needed)."""

from __future__ import annotations

import hashlib
import importlib.util
import struct
import sys
from pathlib import Path
from types import ModuleType

import pytest

TOOLS = Path(__file__).resolve().parent.parent

# A synthetic stand-in for nut00a.c with two rows per table; the numbers are fixture text only.
FIXTURE = """\
/*
**  Copyright (C) 2013-2023, NumFOCUS Foundation.
**  Derived, with permission, from the SOFA library.  See notes at end of file.
*/
{
   static const struct {
      int nl,nlp,nf,nd,nom;
      double sp,spt,cp;
      double ce,cet,se;
   } xls[] = {

   /* 1- 10 */
      { 0, 0, 0, 0, 1,
         -17.0, -1.5, 3.0, 9.0, .5, 2e3},
      {-1, 0, 2,-2, 2,  -1.25, 0.0, 4., 5.0, -6.0, 7.0}
   };

   static const struct {
      int nl, nf, nd, nom, nme, nve, nea, nma, nju, nsa, nur, nne, npa;
      int sp,cp;
      int se,ce;
   } xpl[] = {
      { 0, 0, 0, 0, 0,  0,  8,-16, 4, 5, 0, 0, 0, 1440,   0,    0,   0},
      { 0, 1,-1, 1, 0,  0,  3, -8, 3, 0, 0, 0, 2, -114,   0,    0,  61}
   };
}
/*----------------------------------------------------------------------
**  Copyright (C) 2013-2023, NumFOCUS Foundation.
**  All rights reserved.
**
**  POSSIBILITY OF SUCH DAMAGE.
*/
"""


def load() -> ModuleType:
    spec = importlib.util.spec_from_file_location(
        "erfa_nut00a_table", TOOLS / "erfa_nut00a_table.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


# Verifies: DEP-009
def test_rows_are_copied_verbatim_in_source_order() -> None:
    mod = load()
    ls, pl = mod.extract(FIXTURE, luni_solar_rows=2, planetary_rows=2)
    assert ls[0] == (["0", "0", "0", "0", "1"], ["-17.0", "-1.5", "3.0", "9.0", ".5", "2e3"])
    assert ls[1][0] == ["-1", "0", "2", "-2", "2"]
    assert pl[1] == (
        ["0", "1", "-1", "1", "0", "0", "3", "-8", "3", "0", "0", "0", "2"],
        ["-114", "0", "0", "61"],
    )


# Verifies: DEP-009
def test_wrong_row_count_or_shape_is_refused() -> None:
    mod = load()
    with pytest.raises(ValueError, match="expected 678 rows in xls"):
        mod.extract(FIXTURE)
    bad = FIXTURE.replace("-1.25, 0.0,", "-1.25,")
    with pytest.raises(ValueError, match="fields"):
        mod.extract(bad, luni_solar_rows=2, planetary_rows=2)
    bad = FIXTURE.replace("-114,", "x,")
    with pytest.raises(ValueError, match="unexpected literal"):
        mod.extract(bad, luni_solar_rows=2, planetary_rows=2)


# Verifies: DEP-009
def test_c_literals_become_rust_literals_with_the_same_value() -> None:
    mod = load()
    cases = {".5": "0.5", "4.": "4.0", "2e3": "2.0e3", "-17.0": "-17.0", "+3": "3.0"}
    for c, rust in cases.items():
        assert mod.rust_float(c) == rust
        assert float(rust.replace("_", "")) == float(c)
    assert mod.rust_int("+7") == "7"
    assert (
        mod.rust_hex64(0x0123456789ABCDEF) == "0x0123_4567_89ab_cdef"
    )  # lint: allow-literal(formatting fixture, not a physical value)


# Verifies: DEP-009, PHY-024
def test_checksums_follow_the_documented_byte_layout() -> None:
    mod = load()
    # FNV-1a 64 reference values: the empty string and "a".
    assert mod.fnv1a64(b"") == 0xCBF29CE484222325  # lint: allow-literal(FNV-1a 64 offset basis)
    assert (
        mod.fnv1a64(b"a") == 0xAF63DC4C8601EC8C
    )  # lint: allow-literal(FNV-1a 64 published test value for "a")
    ls, pl = mod.extract(FIXTURE, luni_solar_rows=2, planetary_rows=2)
    want = bytearray()
    for mult, coeff in ls:
        want += b"".join(struct.pack("<q", int(m)) for m in mult)
        want += b"".join(struct.pack("<d", float(c)) for c in coeff)
    assert mod.checksum_luni_solar(ls) == mod.fnv1a64(bytes(want))
    want = bytearray()
    for mult, coeff in pl:
        want += b"".join(struct.pack("<q", int(v)) for v in mult + coeff)
    assert mod.checksum_planetary(pl) == mod.fnv1a64(bytes(want))


# Verifies: DEP-009
def test_output_carries_sha_rows_checksums_and_licence(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    mod = load()
    monkeypatch.setattr(mod, "LUNI_SOLAR_ROWS", 2)
    monkeypatch.setattr(mod, "PLANETARY_ROWS", 2)
    monkeypatch.setattr(mod.extract, "__defaults__", (2, 2))
    src = tmp_path / "nut00a.c"
    src.write_text(FIXTURE, encoding="utf-8")
    sha = hashlib.sha256(FIXTURE.encode()).hexdigest()
    assert mod.main([str(src), "--expect-sha256", "0" * 64]) == 1
    assert capsys.readouterr().out == ""
    assert mod.main([str(src), "--expect-sha256", sha]) == 0
    out = capsys.readouterr().out
    assert sha in out
    assert "pub(crate) static XLS: [([i8; 5], [f64; 6]); 2] = [" in out
    assert "    ([0, 0, 0, 0, 1], [-17.0, -1.5, 3.0, 9.0, 0.5, 2.0e3])," in out
    assert "pub(crate) static XPL: [([i8; 13], [i16; 4]); 2] = [" in out
    assert "    ([0, 1, -1, 1, 0, 0, 3, -8, 3, 0, 0, 0, 2], [-114, 0, 0, 61])," in out
    assert "XLS_FNV1A64: u64 = 0x" in out
    assert "XPL_FNV1A64: u64 = 0x" in out
    assert out.rstrip().endswith("// POSSIBILITY OF SUCH DAMAGE.")
