<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# SGP4 reading note: AIAA 2006-6753, Appendices D and E (ADR-0023 step C2, part a)

**Status.** This note records what was read of the SGP4 publication for CLK-007, and how. It goes with the pre-registered SGP4 vectors in [`tests/vectors/sgp4.toml`](../../tests/vectors/sgp4.toml) and the two golden tables they pin. Sections 1 to 7 are part a (the vectors; no SGP4 code existed then). Sections 8 to 10 are part C2b (2026-12-29/30): the equation sources read for the near-Earth crate `ferroastro-sgp4`, an incident, and the licence basis. No SGP4 source code in any language was read in either part.

## 1. The pinned publication

| Item | Value |
|---|---|
| Work | D. A. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, "Revisiting Spacetrack Report #3: Rev 3", AIAA 2006-6753 (AIAA/AAS Astrodynamics Specialist Conference, Keystone CO, 21–24 August 2006) |
| File | `AIAA-2006-6753-Rev3.pdf`, linked as "Revision 3" from celestrak.org/publications/AIAA/2006-6753/ |
| SHA-256 | `3720341442fcda0d22c51c1803700e0921b63872e85f9576772ba28d4ec1d07d` |
| Size, pages | 667 908 bytes, 94 pages (`pdfinfo`) |
| Printed revision line | "AIAA 2006-6753-Rev3" (page header of page 1); title "Revisiting Spacetrack Report #3: Rev 3" |
| PDF metadata | created 2017-11-07 (`pdfinfo` CreationDate); title "Microsoft Word - AIAA 2006-6753 Revisiting Spacetrack Report 3 Rev 3.docx" |
| Retrieved | 2026-12-28T17:29Z |
| Committed | **No.** The PDF stays out of the repository (DEP-017); only the SHA-256 above is recorded. |

**Why Rev 3.** The CelesTrak page offers the original paper and three revisions. ADR-0023 asks for "the PDF as distributed" without naming one. Rev 3 is the latest, and its Appendix E is the version the authors maintain: it states the mode used and lists the changes from the original paper. The other three files were downloaded only to record their hashes and were not opened:

| File | Bytes | SHA-256 |
|---|---|---|
| `AIAA-2006-6753.pdf` (original) | 1 181 337 | `ccfe6a3e56acc8310882eaa443abfe84293f53a15e3bc70ed29922bca3e48fb8` |
| `AIAA-2006-6753-Rev1.pdf` | 662 029 | `91aa0ad3773014130f5e75392b0da5e96c19f7c7ed486938e88d45e1f596b63b` |
| `AIAA-2006-6753-Rev2.pdf` | 667 568 | `538a5c0ea174eb569bbc258011717142a26d72871ab07cc64ee5fa3773164b16` |

The source-code archive linked from the same page was not downloaded.

## 2. Pages read, and how the code listing was avoided

ADR-0023 §2 and CLK-007 forbid reading "Appendix F – Computer Code Listing". The PDF has no table of contents page (page 1 is the title, abstract and introduction). The appendix page ranges were then found with a per-page scan that is recorded below as an incident (step 3):

1. `pdfinfo` for the page count (94).
2. `pdftotext -layout -f 1 -l 1` of page 1 only, to look for a table of contents. There is none.
3. **Incident.** For each page from 2 to 94, a script ran `pdftotext` and printed only three things: the number of lines containing `;`, the number containing `{` or `}`, and any line starting with the word "Appendix", cut to 70 characters. No other page text was displayed, stored or used. But the text of every page was extracted in memory, including pages 49–94, which hold Appendix F. That breaks the working rule for this step, which forbids extracting any page range that could include the code listing, not only displaying it. What reached a reader from pages 49–94 was the Appendix F heading line and two counts per page; no code text was displayed, and nothing from those pages is used anywhere in FerroAstro. The incident was raised with the founder, who decided on 2026-12-28 "Accept, record, fresh coder (Recommended)": the vectors from pages 34–48 are kept, and the SGP4 code is written by an author that has never opened the PDF (ADR-0023, amendment of 2026-12-28). A later reader should find the ranges another way (for example from the page labels or by extracting one page at a time from the front, stopping at the first Appendix F heading). The result of the scan:
   - "Appendix A – Organizational Nome[nclature]" on page 29, B on page 30, C ("TEME Coordinate S[ystem]") on page 32;
   - "Appendix D – Test Case List[ing]" on page 34, "Appendix E" on page 36;
   - "Appendix F – Computer Code Lis[ting]" on page 49;
   - lines with `;` or braces appear on almost every page from 51 to 94. Before that, only pages 4 and 30 have any, one or two lines with `;` and no braces. Pages 34 to 50 have none.
4. Only these ranges were extracted and read:

| Pages | Content | Read |
|---|---|---|
| 1 | title, abstract, start of the introduction (table-of-contents search) | yes |
| 34–35 | Appendix D, "Test Case Listing" (`SGP4-VER.TLE`) | yes |
| 36–48 | Appendix E, "Test Case Results Listing" (`TCPPVER.OUT`) | yes |
| 2–33 | the main text, Appendices A–C | **no** (not needed for this step) |
| 49–94 | Appendix F, the code listing | **no** |

No page that was read (the table above) contained C or C++ code: the transcription tool also refuses any extracted range that contains `;`, braces, `#include` or a C function signature, and no extraction was refused. Page 49 holds the Appendix F heading. It was not extracted by the transcription tool, though the page-locating scan of section 2 (incident) extracted it in memory with every other page; nothing from it was displayed beyond its heading line and counts, or used. So the last rows of the second block for catalogue number 20413 (deep space, out of scope), if any continue past page 48, were not read.

The main text was not read for this step. C1 had read its page 4 only ([clk-error-model.md](clk-error-model.md), sources), without a hash.

## 3. What Appendix E states about the mode

Quoted from the introduction to Appendix E (page 36):

> "Note that this version includes the results of the Lyddane choice using the perturbed inclination as indicated in the GSFC code, and also uses the WGS-72 constants. [...] The coordinate system should be considered as TEME of date. The only differences from the original paper is satellite 23599 which had small changes as a result of the consistency with AFSPC option, and some additional satellites that were added to test error characteristics. The dates are adjusted for the leap second for satellite 20413, but this was done outside the SGP4 routine. These test case results were run using the 'a', '72' options to best emulate AFSPC operation."

So the registered mode is: WGS-72 constants, the Lyddane choice with the perturbed inclination, the options 'a' and '72', and TEME of date output. **The numeric WGS-72 constants are not printed in Appendices D or E.** The SGP4 step takes them from the paper's text and registers them then.

Appendix D (page 34) explains the three numbers appended to each line 2: "the ephemeris starting minutes from epoch (MFE) to the ending MFE, and the delta time step in minutes. These values will not be in TLE's downloaded from the internet."

## 4. Transcription

[`tools/goldens/sgp4_aiaa2006.py`](../../tools/goldens/sgp4_aiaa2006.py) checks the PDF's SHA-256, runs `pdftotext -layout` on pages 34–35 and 36–48 only (it refuses any range reaching page 49), and writes:

- [`tests/goldens/sgp4-aiaa2006-tle.csv`](../../tests/goldens/sgp4-aiaa2006-tle.csv): the 33 Appendix D cases in printed order (catalogue number 20413 appears twice, with two time ranges).
- [`tests/goldens/sgp4-aiaa2006-tcppver.csv`](../../tests/goldens/sgp4-aiaa2006-tcppver.csv): the 158 Appendix E rows of the nine near-Earth cases, with positions and velocities copied as printed.

**TLE columns.** Text extraction collapses the fixed-column spacing of the printed TLEs. The tool rebuilds each line at the standard columns from its whitespace-separated fields. Each rebuilt line is then checked against the TLE checksum, the modulo-10 sum of its digits (a minus sign counts 1) printed as the line's last digit. All 18 near-Earth lines pass. Six lines fail: both lines of 33333 and 33335 and line 1 of 33334. These are the three error-condition cases the authors made by editing other cases ("check error code 4", "try and check error code 2", "try to check error code 3 ..."). They are deep space and out of scope, and are kept as printed.

**Completeness.** Every Appendix E block of a near-Earth case starts with an epoch row (0 min, no printed date) and then follows its Appendix D start/stop/step grid with no gap. Three blocks stop before the requested end; Appendix E gives no reason. The Appendix D comments for these cases are:

| Case | Catalogue | Requested stop | Last printed | Appendix D comment |
|---|---|---|---|---|
| 12 | 22312 | 1440 min | 474.2028672 min | "last tle given, decayed 2006-04-04, day 94" |
| 23 | 28350 | 2880 min | 1440 min | "Near Earth, perigee = 127.20 (< 156) s4 mod" |
| 27 | 29141 | 440 min | 420 min | "Last stage of decay - lost in under 420 min" |

What an implementation must return after the last printed time is left to the SGP4 step, which will take it from the paper's text. These vectors register only the printed rows. (The near-Earth crate's phased step does not settle this; see §5, "Phased".)

`tools/tests/test_goldens_sgp4_aiaa2006.py` checks the table pins, the counts, the TLE structure and checksums, the scope rule and the time grids.

## 5. Scope

ADR-0023 §2 needs the near-Earth branch only. A case is on the deep-space branch when its period, 1440/n minutes with n the printed mean motion in revolutions per day, is 225 min or more. The nearest cases to that boundary are catalogue 5 (10.82 rev/day, 133 min, near) and 16925 (4.89 rev/day, 295 min, deep), so the difference between the printed (Kozai) mean motion and the recovered (Brouwer) mean motion that SGP4 uses cannot move a case across it.

- **In scope (9):** 5, 6251, 22312, 28057, 28350, 28872, 29141, 29238, 88888.
  **Phased (founder decision 2026-12-30, "Phase it: 4 cases first").** The near-Earth crate is verified against 5, 6251, 29238 and 88888 only (13, 25, 13 and 13 rows). The other five are deferred (ADR-0023, amendment of 2026-12-30) but **not refused**: today 22312 gives states for its first 22 rows and `FA-E1804` at its last; 28057 gives `Ok` states for all 25 rows, outside tolerance (1.45×10⁻⁵ km); 28350 gives states for its first 9 rows and `FA-E1804` for the last 4; 28872 gives `FA-E1804` at initialisation; 29141 gives `Ok` states for all 22 rows, outside tolerance (30.67 km at 420 min). The CLK-007 test pins these outcomes.
- **Out of scope (24, registered as such):** 4632, 8195, 9880, 9998, 11801, 14128, 16925, 20413 (twice), 21897, 22674, 23177, 23333, 23599, 24208, 25954, 26900, 26975, 28129, 28623, 28626, 33333, 33334, 33335. Their Appendix E rows are not transcribed in this step.

One observation about an out-of-scope block, recorded without further reading: in the extracted text the 22674 block jumps from 120 min to 2400 min. Whether that gap is in the PDF or comes from the text extraction was not checked.

## 6. Tolerances

Appendix E prints positions to 8 decimals in km and velocities to 9 decimals in km/s, so the printed half-units are 5×10⁻⁹ km and 5×10⁻¹⁰ km/s. Each case has two vectors, the largest component difference in position and in velocity. Their tolerances are an **implementation budget**, not the printed precision:

- **Position: 1×10⁻⁶ km (1 mm).** Two correct double-precision SGP4 implementations need not agree to the printed rounding. libm transcendentals are not correctly rounded, operation order and FMA contraction differ, and the Kepler iteration stops at a tolerance. Each of these perturbs the argument of latitude. After 4320 min at up to 16.5 rev/day that angle reaches about 310 rad, and one ulp of it (5.7×10⁻¹⁴ rad) at the largest printed radius (1.02×10⁴ km) is already 5.8×10⁻¹⁰ km. A few tens of ulps therefore exceed the printed half-unit. 1 mm leaves room for about 1700 such ulps. It is still a millionth of SGP4's own LEO accuracy (`CLK-SGP4-EPOCH-ERR`, 1 km), so a modelling or transcription error is caught.
- **Velocity: 2×10⁻⁹ km/s.** The same differences move the velocity by about n times the position error, with n at most 1.2×10⁻³ rad/s (shortest in-scope period 87.4 min): 1.2×10⁻⁹ km/s. Adding the printed half-unit and rounding up gives 2×10⁻⁹ km/s.

The paper's main text may state the precision its authors expect between implementations. It was not read for this step, so as not to widen the extraction after the incident in section 2. Changing these bounds needs evidence and the `golden-change` label.

**Decision.** The founder accepted this budget on 2026-12-28 ("1 mm budget, amend ADR (Recommended)"). ADR-0023 §2 and the CLK-007 acceptance are amended to match (ADR-0023, amendment of 2026-12-28 on SGP4 tolerances).

**Vector kinds.** Appendix E is the output of the authors' SGP4 run, so the position and velocity vectors are `computed-reference` (TST-003, ADR-0004). Their `engine` names that run and its mode. Their `generated_by` names the publication, as the ERFA `t_erfa_c.c` vectors name that file: the hex after `@` is the first 40 hex digits of the PDF's SHA-256, because the schema allows at most 40. The transcriber's own commit is in each golden table's `# generated_by:` line; it cannot be named in a vector, because the ratchet rejects a `generated_by` commit made in the same pull request. The four counts are `defined`: they count the test set as the publication defines it.

## 7. Not done in this part of C2

- The SGP4 crate itself (C2, later part). Done for the near-Earth branch in part C2b, sections 8 to 10 below.
- The ADR-0023 entry checks that are also listed under C2: the ELT detector cone half-angle (§3, "The cone"), the cited elevation masks (§3), and the exact title of source [13]. They are left for a later part of C2.
- A pyerfa differential golden for `gmst82`. This part registers ERFA's own `t_erfa_c.c` value (`ERFA-T-GMST82-VALUE`). Adding a `gmst82` column to `tests/goldens/erfa-earth-pyerfa.csv` needs its generator change to land first (TST-004).

## 8. Part C2b: the equation sources read for the near-Earth crate (2026-12-29)

The near-Earth crate `ferroastro-sgp4` was written by a coder that opened neither publication. A separate reader transcribed a specification from them, and the coder worked only from that specification and the vectors registered in parts a (sections 1 to 7). The specification and its page record are working files, not committed; this section summarises them.

**AIAA 2006-6753 Rev 3, pages 1–33 (pass 1).** The same pinned PDF (section 1; SHA-256 checked again before reading). Pages 1 to 33 were extracted one page at a time with `pdftotext -layout`, in ascending order; from page 8 on, each page was first screened by a script that printed only counts of code markers, and was displayed only when the flags turned out to be prose. Figure 11 (page 30) was also rendered as an image to count the TLE columns. Pages 34 to 94 were not extracted in this pass. Used from these pages: the TLE format and checksum (pp. 4–5, 30–31), the TEME frame (p. 5), the WGS-72 constants of Table 2 (p. 15), the perigee thresholds and case notes of Table 1 (pp. 13–14), the Kepler-solver history (pp. 7, 17), and the Appendix C example (p. 32). The finding of pass 1: these pages do not print the SGP4 equations. Page 4 says that "the complete equations for SGP4/SDP4 are given in Hoots et al. (2004), they are not repeated here" ([doi:10.2514/1.9161](https://doi.org/10.2514/1.9161)).

**Spacetrack Report No. 3, mathematics only (pass 2).** Authorised by the founder on 2026-12-29 ("Spacetrack Report #3, maths only (Recommended)"; ADR-0023, amendment of 2026-12-30). F. R. Hoots and R. L. Roehrich, *Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets*, December 1980, package compiled by T. S. Kelso, 1988.

| Item | Value |
|---|---|
| URL | [celestrak.org/NORAD/documentation/spacetrk.pdf](https://celestrak.org/NORAD/documentation/spacetrk.pdf) (HTTP 200, no redirect) |
| Retrieved | 2026-12-29 |
| Size, pages | 484 938 bytes, 91 PDF pages (printed page = PDF page − 3 from PDF page 4) |
| SHA-256 | `0ac48df7724b857c14431764a7baa0bf9aa64e570e3941b7244a15cdaea708bd` |
| Distribution | "APPROVED FOR PUBLIC RELEASE; DISTRIBUTION UNLIMITED" (PDF page 3) |
| Committed | **No** (DEP-017) |

Pages read, one page per call, each screened first for FORTRAN markers and then displayed (equation pages also rendered as images to read sub- and superscripts):

| PDF pages | Printed | Content | Used for |
|---|---|---|---|
| 1–5 | i–2 | title, contents, distribution statement, introduction (225-minute near/deep rule), compatibility (recovered mean motion) | citation, branch test |
| 6 (lines 1–15 only) | 3 | end of Section 4: internal units (Earth radii, minutes); reading stopped at the SGP heading | units |
| 13–18 | 10–15 | Section 6, the SGP4 equations | all near-Earth equations |
| 79–81 | 76–78 | Section 12, constants and symbols | constants, units |
| 88 | 85 | Section 14, sample implementation (prose, timing table) | single-precision note |

Not extracted: PDF pages 7–12 (SGP), **19–23 (the SGP4 FORTRAN listing)**, 24–78 (SDP4, SGP8, SDP8, DEEP, driver and function subroutines), 82–87 (sample test cases) and 89–91. No extracted page contained FORTRAN statements; every screening flag was the prose word "COMMON".

## 9. Incident: FORTRAN fragments on AIAA page 6 (pass 1)

Page 6 of the AIAA paper was displayed in full by its single-page extraction before its content was known. It holds two FORTRAN statement fragments for the Greenwich hour angle (constant assignments and a `DMOD` expression), next to prose on time systems and the GMST 1982 formula. These are not SGP4 propagation code. **Nothing from page 6 is used:** not the fragments, not its GMST formula (FerroAstro's `gmst82` comes from ERFA), and not its prose on the two-digit year. For that reason the epoch-year pivot (57) is a registered FerroAstro choice (ADR-0023, amendment of 2026-12-30), not a reading of the paper. After this page, every page was screened for code markers before display. No other page read in either pass contained program source.

### 9.1 Values that match the reference code (prior knowledge)

No reference SGP4 code was opened for this crate. Three numeric choices nevertheless equalled the values commonly cited for the widely used reference SGP4 code, and the record says so. One of them has since been replaced:

| Value | Where | Basis in the sources read |
|---|---|---|
| 1.5×10⁻¹² guard on 1 + cos i near 180° (first value, **replaced**) | `INCLINATION_180_GUARD` | **None.** AIAA p. 15 calls for "a tolerance" without a value (transcribed spec §15.5, C6, §16.2). The value was chosen from the coder's prior general knowledge. Replaced on founder decision 2026-12-30, "Replace with a derived value (Recommended)", by the derived √ε/2 = 2⁻²⁷ ≈ 7.45×10⁻⁹ (below). |
| 0.95 rad bound on each Kepler step | `KEPLER_MAX_STEP` | Within the "0.9 – 1.0" of AIAA p. 17. |
| Two-digit year pivot 57 | `tle::EPOCH_YEAR_PIVOT` | **None**; 57 has a rationale, not a source: 1957, the first year of artificial satellites. Page 6 prose not used (§9). |

One internal field name that came from the same prior knowledge was renamed to a descriptive one (`node_drag_coef`, the S-29 coefficient).

**Derived guard (founder decision 2026-12-30, "Replace with a derived value (Recommended)").** Before the pull request opened, a fresh coder derived the guard from the transcribed specification and `f64` arithmetic alone:

- *What it protects.* Of S-1 to S-39, only S-35b divides by 1 + θ (θ = cos i₀): 𝕃_L ∝ sin i₀ · (3 + 5θ)/(1 + θ). No other equation divides by 1 + θ or by sin i₀. The guard replaces the denominator by max(1 + θ, guard).
- *Criterion.* The denominator, and with it the quotient (3 + 5θ)/(1 + θ), keeps a relative rounding error of at most √ε (ε = 2⁻⁵², `f64::EPSILON`), i.e. at least half of its significand bits are correct. Every term is finite either way.
- *Derivation.* For θ in [−1, −½] adjacent `f64` values are ε/2 apart and 1 + θ is formed exactly, so its error is that of θ, below ε/2; rounding i₀ adds at most ε·sin i₀ (negligible in the band). (ε/2)/(1 + θ) ≤ √ε gives 1 + θ ≥ √ε/2 = 2⁻²⁷ ≈ 7.45×10⁻⁹.
- *Behaviour.* With 1 + cos δ ≈ δ²/2 (δ = 180° − i₀), the clamp binds for δ < 2⁻¹³ rad ≈ 0.007°, i.e. TLE inclinations 179.9931° to 180.0000°; there 𝕃_L stays bounded and continuous in i₀. A unit test propagates inclinations of 180°, 179.9999° and 179.999° and checks finite states. The four in-scope cases (inclinations 34° to 98°) are unchanged.

## 10. Licence basis for the AIAA data

Founder decision 2026-12-29: "Citation is enough (Recommended)". The basis, a factual summary and not legal advice:

> Neither the AIAA 2006-6753 Rev 3 paper nor its CelesTrak FAQ grants an explicit licence for the paper's text or tabulated results; the FAQ's "no license ... use it for any purpose" statement and its citation request cover the authors' code, which FerroAstro does not use (ADR-0023 §2). FerroAstro does not copy the paper's text. It uses (i) mathematical relations and physical constants, as facts and methods, re-expressed in its own words and code; (ii) the Appendix D test TLEs, which the paper (p. 13) identifies as public CelesTrak element sets, apart from the two STR#3 cases taken from the 1980 U.S. Air Force report; and (iii) the Appendix E numeric results, which are used only as verification references with a full citation and the PDF's SHA-256 pin. The PDF itself is not committed (DEP-017). Following the authors' request, the publication is cited, with a link to [celestrak.org/publications/AIAA/2006-6753/](https://celestrak.org/publications/AIAA/2006-6753/), in the vectors, the golden headers and the crate documentation.

Spacetrack Report No. 3 is marked approved for public release with unlimited distribution. FerroAstro uses its equations, re-expressed in its own code, with citation; no text or listing is copied.
