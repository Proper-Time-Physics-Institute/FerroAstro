<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
# Parity contract: `ferroastro-erfa` against ERFA 2.0.1

This is the standing agreement that the differential tests enforce for the ERFA port. The
reviewer notes (which routine maps to which, the tests, the divergences, the gaps) are in
[PORTING.md](PORTING.md). The format follows the porting skills of
[rewrite-rs/skills](https://github.com/rewrite-rs/skills) (BSD-3-Clause): `port-to-rust`,
whose `PARITY-CONTRACT.md` gives the four questions and the triage rule, and `port-from-c`.

**Why it is a separate file and not a section of PORTING.md:** the skill treats the contract
as a file in its own right. It changes only by deliberate decision and only in the same commit
as the harness. PORTING.md is a reviewer note that changes whenever coverage changes. Keeping
the two apart means a coverage update cannot quietly edit the contract.

## Source and end state

- **Source implementation:** ERFA 2.0.1 (BSD-3-Clause), git tag `v2.0.1`, as pinned in the
  crate docs (`src/lib.rs`) and in `NOTICE`. We port from ERFA and never from SOFA
  ([ADR-0003](../../docs/adr/0003-time-scales-hifitime-plus-erfa-port.md), DEP-009, LIC-004).
  No SOFA file is read, copied or used as an oracle input.
- **Runnable source used for comparison:** pyerfa 2.0.1.5, which wraps the original ERFA 2.0.1
  C library (REF-009). The goldens are made by running the C code, so the comparison runs both
  implementations. It is not a comparison against documentation alone.
- **End state: A (replacement).** `ferroastro-erfa` is a standalone `no_std` Rust crate. No
  binding layer existed at any stage and nothing outside Rust imports it. The ERFA C code was
  never part of this repository, so there is nothing to delete at cut-over. pyerfa stays only
  as the test oracle, inside the isolated `ci/oracles/erfa` image.

## The four questions

- **Unit of parity:** one call to a public routine, made with binary64 inputs. Each ERFA output
  (return value, output argument or matrix element) is compared with what the Rust routine
  returns for the same output, instantiated at `R = f64`. ERFA has a status integer that can be
  non-zero, and for those routines the status is part of the unit (see "Status").
- **Acceptable differences** (a closed list):
  1. *Names and shapes.* The `era` prefix is dropped and names are lower case. Output pointers
     become return values or structs (`P06e`, `Pfw06`, `Calendar`, `Nutation`, `Pn06`, `Pn06a`,
     the `(x, y)` pairs of `bpn2xy` and `xy06`, and the `(x, y, s)` triple of `xys06a`). `eraCr` (copy an r-matrix) has no counterpart, because
     the matrix type is `Copy`. `eraIr` becomes a
     constructor (`ir::<R>()` takes no argument). The in-place `eraRx`, `eraRy` and `eraRz` take the
     matrix by value and return the result. Statuses that are always 0 are not returned.
  2. *Status integer becomes an error value.* A non-zero ERFA status becomes an `ErfaError`
     variant that has a stable `FA-E080x` code. `ErfaError::erfa_status()` returns the ERFA
     integer, so a caller can still branch on the same classes.
  3. *Double-double backend.* With `R = DoubleDouble`, results may differ from the binary64
     golden by the rounding of the golden itself. The defined decimal constants are exact to
     106 bits there: 32.184 s, `L_B`, `L_G`, `TDB_0`, π/648000 and, since M7 sub-step 1, the two
     IAU 2000 Earth rotation angle constants of `era00` (`0.7790572732640` and
     `0.00273781191135448`; the list ADR-0018 section 4 asks the port PR for). The vector tolerances below
     bound this. It is a precision gain and not a parity obligation: the binary64 instance is
     the one that has to match ERFA.
  4. *Platform transcendental functions.* `sin`, `cos`, `atan2`, `atan` and `sqrt` come from the platform
     or `libm`, as in the C build. A difference of the last ulp, caused only by the maths library
     and held within the tolerance vectors, is acceptable. In the run measured on 2026-12-13,
     every binary64 compared instant or value showed zero difference, except TT↔TDB (see
     PORTING.md). In the run of 2026-12-28, `nut06a`, which sums 1 365 `sin`/`cos` terms,
     differed from the golden by one ulp in 4 of its 206 comparisons (PORTING.md). In the run of
     2026-12-29, `pnm06a` differed by one ulp in 54 of its 927 element comparisons, `eo06a` by
     a few ulps in 30 of 103 rows, and `ee06a` by one ulp of a sidereal time (8.9e-16 rad) in
     1 of 103 rows. In the run of 2026-12-30 (sub-step 4), `xys06a` differed in 13 of its 206
     X, Y comparisons and in 13 of its 103 end-to-end s comparisons, `c2i06a` in 93 and `c2ixys`
     with the offsets in 100 of 927 element comparisons each, by at most one or two ulps; they
     follow from the `pnm06a` ulps above (the X, Y are its bottom row) and have not been traced
     further. These are traced to the maths library: pyerfa calls the host C library,
     while the port's binary64 calls the pinned pure-Rust `libm` crate (PORTING.md, "Sub-step 3
     maxima" and "Where the `f64` ulps come from"; not traced to a single term). The counts
     are asserted exactly by `F64_DIFFER` in `crates/ferroastro-frames/tests/ref009_pyerfa_earth.rs`. Those zeros
     are measurements: the tests enforce the tolerance, not zero.
- **Unacceptable differences:**
  - any numeric result outside its pre-registered tolerance vector, in either backend;
  - a different error *class* (ERFA status value) for the same input, or a result returned where
    ERFA reports an error, or the reverse;
  - narrower input acceptance: a two-part date split that ERFA accepts but the port rejects;
  - a calendar date (`year`, `month`, `day`) that differs from ERFA by any amount.
- **Measurement:**
  - *Run-both corpus:* `tests/goldens/erfa-time-pyerfa.csv` (223 epochs) and
    `tests/goldens/erfa-frames-pyerfa.csv` (113 epochs), 1550–2650, and
    `tests/goldens/erfa-earth-pyerfa.csv` (103 epochs, 1800–2200, synthetic UT1 and EOP inputs;
    ADR-0018). All are written by pyerfa 2.0.1.5 and pinned by SHA-256 in their vectors. The PR-fast tests compare the port
    with them in `f64` and in double-double on every CI run. The comparison is reported with
    a denominator: rows, comparisons and maximum difference per quantity (PORTING.md,
    "Differential evidence").
  - *Characterization:* ERFA's own reference values from `src/t_erfa_c.c`, which are
    `tests/vectors/erfa-t_erfa_c*.toml`, at least one call per ported routine (DEP-009).
  - *Oracle reproducibility:* the manual `oracles` workflow (`.github/workflows/oracles.yml`)
    rebuilds the pyerfa image and regenerates the goldens. The `check` job then requires
    the data rows to be byte-identical to the committed files (`tools/oracles/compare_goldens.py`).
  - *Done* means zero results outside tolerance across both golden files, in both backends.
    It also means every `t_erfa_c.c` value is reproduced within ERFA's own `vvd` tolerance.

## Tolerances (pre-registered vectors)

| Quantity | Vector | Bound |
|---|---|---|
| TT↔TAI, TT↔TDB, TDB↔TCB, TT↔TCG (s) | `PYERFA-TT-TAI-MAX-DIFF`, `PYERFA-TT-TDB-MAX-DIFF`, `PYERFA-TDB-TCB-MAX-DIFF`, `PYERFA-TT-TCG-MAX-DIFF` (`tests/vectors/time-scales.toml`) | 1e-9 s |
| `dtdb`, geocentric and topocentric | `PYERFA-DTDB-MAX-DIFF` | 1e-14 s |
| `jd2cal` fraction of day | `PYERFA-JD2CAL-FD-MAX-DIFF` (the date itself must be equal) | 1e-15 d |
| `obl06`, `p06e`, `eqec06`/`eceq06` angles | `PYERFA-OBL06-MAX-DIFF`, `PYERFA-P06E-MAX-DIFF`, `PYERFA-EQEC-ECEQ-MAX-DIFF` (`tests/vectors/frames.toml`) | 1e-12 rad |
| `pmat06`, `ecm06`, ECLIPJ2000 matrix elements | `PYERFA-PMAT06-MAX-DIFF`, `PYERFA-ECM06-MAX-DIFF`, `PYERFA-ECLIPJ2000-MAX-DIFF` | 1e-12 |
| `era00`, `gmst06` angles, compared modulo 2π | `PYERFA-ERA00-MAX-DIFF`, `PYERFA-GMST06-MAX-DIFF` (`tests/vectors/earth-orientation.toml`) | 1e-12 rad |
| `nut06a` `Δψ` and `Δε`, compared directly | `PYERFA-NUT06A-MAX-DIFF` (`tests/vectors/earth-orientation.toml`) | 1e-13 rad |
| `pnm06a` matrix elements | `PYERFA-PNM06A-MAX-DIFF` | 1e-12 |
| `eo06a`, `ee06a`, compared directly | `PYERFA-EO06A-MAX-DIFF`, `PYERFA-EE06A-MAX-DIFF` | 1e-15 rad |
| `gst06a`, compared modulo 2π | `PYERFA-GST06A-MAX-DIFF` | 1e-12 rad |
| `s06` at the golden's `xys06a` X, Y, against the `xys06a_s` column | `PYERFA-XYS06A-S-MAX-DIFF` | 1e-18 rad |
| `xys06a` X and Y, end to end | `PYERFA-XYS06A-MAX-DIFF` | 1e-14 rad |
| `xys06a` s, end to end (`f64` only; see PORTING.md, "Sub-step 4 maxima") | `PYERFA-XYS06A-S-MAX-DIFF` | 1e-18 rad |
| `c2i06a` matrix elements; `c2ixys` elements at X + dX, Y + dY and s = `s06`(TT, X, Y) | `PYERFA-C2I06A-MAX-DIFF`, `PYERFA-C2IXYS-DXDY-MAX-DIFF` | 1e-12 |
| `t_erfa_c.c` values | `ERFA-T-*` | ERFA's own `vvd` tolerance for each value |

These are the bounds as the vectors record them. Several are not yet final. The four
time-scale bounds and all six frames bounds (1e-9 s and 1e-12) are marked **PROVISIONAL** in
their `tolerance_rationale`. `PYERFA-TT-TAI-MAX-DIFF` is also marked "needs human approval".
They come from the work-package briefs and were not derived from measurement. The `era00` and
`gmst06` bounds (1e-12 rad, ERFA's own `vvd` tolerance) are PROVISIONAL too (ADR-0018 vector PRs
#88 and #89), and so is the `nut06a` bound (1e-13 rad, ERFA's `vvd` tolerance for
`t_nut06a`), and so are the sub-step 3 bounds (each ERFA's `vvd` tolerance for the routine,
except the `s` row, whose derivation is in its vector), and so are the sub-step 4 bounds
(likewise ERFA's `vvd` tolerances). The `dtdb`,
`jd2cal` and split-order bounds are pre-registered round-off bounds.

Changing any of these values is a golden change (AGENTS.md rule 1, `golden-change` label).

## Port invariants (self-consistency, not parity)

These checks compare the port with itself, not with ERFA. They are not evidence of parity.

| Invariant | Vector | Bound |
|---|---|---|
| Swapping the parts of a two-part date (and `(JD, 0)` against `(0, JD)`) gives the same instant, in double-double, for the 8 time routines and `dtdb` (`tests/dep009_split_order.rs`) | `ERFA-SPLIT-ORDER-DD-MAX` | 1e-15 s |
| `gst06a` equals `anpm(era00 − eo06a)`, the difference wrapped to ±π, at every row of the Earth-orientation golden's dates, in `f64` and double-double (PHY-025 (c); `ref009_pyerfa_earth.rs`) | `ERFA-GST-ERA-EO-MAX` | 1e-14 rad |
| The series-based `xy06` X, Y agree with the angles-based X, Y of `xys06a` (bottom row of `pnm06a`) at every golden TT date, in `f64` and double-double. This is a model difference, not round-off (ERFA `xy06.c` note 4: 1 µas at present; measured 3.25e-11 rad at 1800–2200). The bound was set in the sub-step 4 port PR after measurement, not pre-registered | `ERFA-XY06-NPB-CIP-MAX` | 1e-10 rad |
| `c2i06a` and `c2ixys` (with the golden's offsets) are orthonormal and their bottom row is the CIP unit vector they were built from, at every golden row. Set in the sub-step 4 port PR from a round-off estimate | `ERFA-C2IXYS-ROTATION-MAX` (`f64`), `ERFA-C2IXYS-ROTATION-DD-MAX` (double-double) | 2e-15, 1e-29 |

## Status

The routines that have a non-zero ERFA status are the only ones where an error class is part of
parity:

| ERFA | Status | Port |
|---|---|---|
| `eraCal2jd` | −1 bad year | `ErfaError::BadYear` (`FA-E0800`) |
| `eraCal2jd` | −2 bad month | `ErfaError::BadMonth` (`FA-E0801`) |
| `eraCal2jd` | −3 bad day (date still computed) | `ErfaError::BadDay` (`FA-E0802`), which carries the MJD ERFA computes |
| `eraJd2cal` | −1 unacceptable date | `ErfaError::DateOutOfRange` (`FA-E0803`) |

These error paths are characterized by unit tests that follow ERFA's documented behaviour. They
are **not** compared with pyerfa (see PORTING.md, "Follow-ups"). Until that comparison exists,
the error paths "match the documented behaviour", which is a weaker claim than parity.

## Triage when the two disagree

1. **ERFA is the contract and the port is wrong:** fix the port.
2. **ERFA has a bug and the contract changes:** the owner of this contract decides, not the
   agent running the port. The decision is dated and recorded here, and the harness and
   vectors are updated in the same PR. A port commit never fixes an ERFA bug as well (see the
   follow-ups in PORTING.md).
3. **The difference is out of scope:** add it to "Acceptable differences" above as a named,
   dated normalization.

An agent never chooses outcome 2 or 3 silently.

## Change log

- 2026-12-13: first written down, recording the contract the existing tests already enforce.
  No test, vector or golden was changed.
- 2026-12-13: wording corrected after the referee review. The split-order check moves to "Port
  invariants", the provisional status of the bounds is stated, the zero `f64` differences are
  described as measured rather than enforced, and `eraIr` is described as a constructor. The
  contract terms are unchanged.
- 2026-12-27 (M7 sub-step 1, ADR-0018): the harness gains `era00` and `gmst06` against the
  Earth-orientation golden, with their pre-registered bounds (also PROVISIONAL), and acceptable
  difference 3 lists the two ERA constants as exact in double-double, as ADR-0018 section 4
  asks of the port PR. No existing bound or golden changed.
- 2026-12-28 (M7 sub-step 2, ADR-0018): the harness gains `nut06a` against the
  Earth-orientation golden, with its pre-registered bound (PROVISIONAL), and `Nutation` joins
  the shapes of acceptable difference 1. The fundamental arguments and `nut00a` are checked
  against their `t_erfa_c.c` values only (the golden has no column for them). No existing bound
  or golden changed, and acceptable difference 3 gains no constant: `nut00a`'s unit factor is
  built from π/648000, already listed.
- 2026-12-28 (ADR-0023 step C2, CLK-005): `gmst82` is ported for TEME. It is checked against
  its `t_erfa_c.c` value only; its coefficients follow divergence 2 (binary64 literals in every
  backend), and its seconds-to-radians factor is 2π/86400, `ERFA_DS2R` bit for bit in `f64`. No
  existing bound or golden changed.
- 2026-12-29 (M7 sub-step 3, ADR-0018): the harness gains `pnm06a`, `eo06a`, `gst06a`, `ee06a`
  and `s06` against the Earth-orientation golden with their pre-registered bounds (PROVISIONAL);
  `s06` is compared at the golden's `xys06a` X and Y against its `xys06a_s` column, under that
  column's bound. The port invariants gain `ERFA-GST-ERA-EO-MAX`. `Pn06`, `Pn06a` and the
  `bpn2xy` pair join the shapes of acceptable difference 1, and `eraCr` is noted as having no
  counterpart. `numat`, `num06a`, `pn06` and `pn06a` are checked against their `t_erfa_c.c`
  values only. No existing bound or golden changed, and acceptable difference 3 gains no
  constant: the `s06` series and the frame-bias date `(ERFA_DJM0, ERFA_DJM00)` are binary64
  values in every backend.
- 2026-12-29 (CLK-005): `gmst82` gains a multi-epoch check, 201 UT1 dates over 1800–2200 in both
  backends, against the IAU 1982 expression as published in IERS Conventions (1996) chapter 5
  (new vectors in `tests/vectors/iau1982-gmst.toml`, bounds `GMST82-IAU1982-TWO-STEP-MAX-DIFF`
  for `f64` and `GMST82-IAU1982-TWO-STEP-MAX-DIFF-DD` for double-double). It is an independent
  check, not a pyerfa comparison. No existing bound or golden changed.
- 2026-12-30 (M7 sub-step 4, ADR-0018): the harness gains `xys06a` (X, Y and s end to end),
  `c2i06a`, and `c2ixys` with the celestial pole offsets against the Earth-orientation golden,
  with their pre-registered bounds (PROVISIONAL). The end-to-end s is checked in `f64` only: in
  double-double it differs from the golden by up to 1.09e-18 rad through −XY/2 of ERFA's binary64
  X, Y (PORTING.md), above the 1e-18 rad bound, so the double-double check of that bound stays
  `s06` at the golden's X, Y (agreeing to 5.65e-21 rad); founder decision of 2026-12-30, "Keep
  f64-only, document". `xy06` has no golden column; it is checked against its `t_erfa_c.c`
  values and, as a port invariant, against the angles-based X, Y. The port invariants gain
  `ERFA-XY06-NPB-CIP-MAX`, `ERFA-C2IXYS-ROTATION-MAX` and `ERFA-C2IXYS-ROTATION-DD-MAX`, new
  vectors written in the port PR (not pre-registered by the M7 entry PRs; the founder kept them
  in this PR, flagged, and approved the 1e-10 rad bound, 2026-12-30). A regression pin hashes
  the `f64` bits of `xy06` at the golden dates, so its ERFA operation order is enforced. The `xy06` pair and
  the `xys06a` triple join the shapes of acceptable difference 1, `eraRy` the in-place rotations,
  and `atan` the transcendental functions of acceptable difference 4. No existing bound or golden
  changed, and acceptable difference 3 gains no constant: the `xy06` series are binary64 values
  in every backend and its unit factors are π/648000 and 1e6.
