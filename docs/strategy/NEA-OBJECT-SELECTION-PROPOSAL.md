<!--
SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
SPDX-License-Identifier: Apache-2.0
-->
# NEA benchmark: proposed object list (ADR-0022 B2)

**Status: approved by the founder, 2026-12-24.** The designations and the SBDB values the rule reads
become the vector file of NEA-001, merged before any fit.

## Founder decisions (2026-12-24), as given

1. List: "Approve all 26 (Recommended)". Phaethon, 2001 ME1 and 2005 UY6 are flagged in the report.
2. NEOCC: "SBDB only (Recommended)". No NEOCC values are published.
3. Debiasing table: "2018 Gaia-era (Recommended)". `debias_2018` is pinned after its provenance is
   confirmed, and the 2014 table is named for comparison.
4. Per-object MPC observations: "Yes (Recommended)". Dated snapshots, each pinned by SHA-256, each pin
   pending founder sign-off; download-only, never committed. (Since signed off, item 5.)
5. Pins: "Sign off all 27" (2026-12-24). All 27 pins (the debiasing table and the 26 observation
   snapshots) are signed off by the founder 2026-12-24.

## Rule as applied

The rule is ADR-0022 "Object selection" and NEA-BENCHMARK-PLAN.md §3, with these exact thresholds
(`tools/nea_select.py`):

| Criterion | Threshold | Source field |
|---|---|---|
| Perihelion distance | q < 0.35 au | `q` |
| Eccentricity | e > 0.6 | `e` |
| Numbered asteroid, NEO group | `sb-ns=n`, `sb-kind=a`, `sb-group=neo` | query constraint |
| Observation arc | at least 20 years (7305.0 days) | `data_arc` |
| Optical observations | at least 200 | `n_obs_used` − `n_del_obs_used` − `n_dop_obs_used` (SBDB's `n_obs_used` counts all types) |
| Published Yarkovsky A₂ | listed by SBDB | `A2` |
| Order and cap | longest arc first, at most 30 | — |
| X05 observations | ranking only, never changes the list | counted from the 26 MPC observation snapshots: 4 objects have X05 rows (see "Other data products") |

**Query.** One request to the JPL SBDB Query API, `https://ssd-api.jpl.nasa.gov/sbdb_query.api`, with
`fields=pdes,full_name,q,e,a,i,data_arc,n_obs_used,n_del_obs_used,n_dop_obs_used,first_obs,last_obs,A1,A2,A3,DT,condition_code`,
`sb-kind=a`, `sb-ns=n`, `sb-group=neo` and `sb-cdata={"AND":["q|LT|0.35","e|GT|0.6"]}`. Retrieved
2026-12-24 13:37:33 UTC (server `Date` header), generic User-Agent. The response (163 objects) has
SHA-256 `a5378996ea4eeb7db02c8fdfd9c71eefe866cc167de13f31f3f3125f0fd1afaa`; it is kept outside the
repository, because JPL redistribution terms are an open item (tests/data/MANIFEST.toml). The SBDB API
page states no terms of use.

**Full-precision query.** The same query with `full-prec=true`, retrieved 2026-12-24 14:29:50 UTC,
SHA-256 `3bbf5ee2551ac2f677ca7a242bd8b523966fd20123da0b2573719283463a45c5` (also kept outside the
repository), is the input the rule is re-applied to and the source of the NEA-001 vector file.

**Funnel** (as `tools/nea_select.py` computes it on the full-precision answer): 163 numbered NEAs
returned → 163 with q < 0.35 au and e > 0.6 → 105 with an arc of at least 20 years → 85 with at least
200 optical observations → **26 with a listed A₂**. The cap of 30 does not bind. On the
reduced-precision answer the code computes 163 → 162 → 104 → 84 → 26: SBDB displays the q of
(378124) as "0.350" (full precision 0.34994), so the client-side q test drops it there. That object
has no A₂ either way, and both answers give the same 26 objects.

Values below are SBDB's reduced-precision display values. The last column is the analytic 1PN perihelion advance
6πGM☉/(c²a(1−e²)) per orbit, scaled to a century (for orientation only, not a registered value).

## Approved list (26 objects)

| # | Object | q (au) | e | a (au) | arc (yr) | optical obs | radar | A2 (au/d²) | 1PN ω̇ ("/cy) |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 1566 Icarus (1949 MA) | 0.186 | 0.8270 | 1.078 | 77.2 | 1773 | 23 | -3.8e-15 | 10.1 |
| 2 | 162004 (1991 VE) | 0.299 | 0.6646 | 0.8908 | 71.1 | 1888 | 2 | 2.4e-14 | 9.2 |
| 3 | 85953 (1999 FK21) | 0.219 | 0.7031 | 0.7389 | 55.1 | 2129 | 3 | -1.3e-14 | 16.2 |
| 4 | 3200 Phaethon (1983 TB) | 0.140 | 0.8897 | 1.271 | 43.2 | 8328 | 8 | -6.3e-15 | 10.1 |
| 5 | 85989 (1999 JD6) | 0.324 | 0.6328 | 0.8831 | 35.1 | 3837 | 15 | -6.2e-15 | 8.7 |
| 6 | 152742 (1998 XE12) | 0.229 | 0.7392 | 0.8781 | 31.1 | 635 | 0 | 1.8e-14 | 11.7 |
| 7 | 137924 (2000 BD19) | 0.092 | 0.8950 | 0.8765 | 29.9 | 1312 | 7 | -3.8e-15 | 26.8 |
| 8 | 137052 Tjelvar (1998 VO33) | 0.238 | 0.8096 | 1.248 | 28.1 | 1726 | 0 | 8.7e-15 | 6.4 |
| 9 | 333889 (1998 SV4) | 0.292 | 0.6420 | 0.8165 | 28.1 | 1306 | 0 | 9.6e-15 | 10.8 |
| 10 | 66391 Moshup (1999 KW4) | 0.200 | 0.6884 | 0.6424 | 27.9 | 3834 | 37 | -6.1e-15 | 22.1 |
| 11 | 437844 (1999 MN) | 0.226 | 0.6653 | 0.6741 | 27.0 | 294 | 4 | 3.8e-14 | 18.5 |
| 12 | 369986 (1998 SO) | 0.220 | 0.6986 | 0.7314 | 27.0 | 302 | 0 | 2.3e-14 | 16.4 |
| 13 | 491007 (2011 GL62) | 0.334 | 0.7070 | 1.14 | 26.1 | 232 | 0 | -3.9e-14 | 5.5 |
| 14 | 455176 (1999 VF22) | 0.343 | 0.7386 | 1.313 | 25.3 | 518 | 6 | -4.9e-14 | 4.3 |
| 15 | 217837 (2001 LC) | 0.340 | 0.6775 | 1.055 | 25.0 | 298 | 0 | 2.4e-14 | 6.2 |
| 16 | 302169 (2001 TD45) | 0.177 | 0.7776 | 0.7967 | 25.0 | 297 | 5 | -2.3e-14 | 17.1 |
| 17 | 141495 (2002 EZ11) | 0.221 | 0.8021 | 1.114 | 24.2 | 1285 | 0 | -1.3e-14 | 8.2 |
| 18 | 276033 (2002 AJ129) | 0.117 | 0.9149 | 1.371 | 24.2 | 720 | 5 | 9.9e-15 | 10.7 |
| 19 | 139359 (2001 ME1) | 0.343 | 0.8697 | 2.635 | 24.0 | 739 | 1 | -2.4e-13 | 1.4 |
| 20 | 153201 (2000 WO107) | 0.200 | 0.7808 | 0.9112 | 23.2 | 1129 | 8 | -1.6e-14 | 12.4 |
| 21 | 247517 (2002 QY6) | 0.246 | 0.6991 | 0.8171 | 23.2 | 666 | 0 | -2.5e-14 | 12.4 |
| 22 | 747011 (2012 PG6) | 0.321 | 0.6160 | 0.8373 | 23.1 | 476 | 4 | 6.6e-14 | 9.6 |
| 23 | 452639 (2005 UY6) | 0.286 | 0.8728 | 2.249 | 20.8 | 223 | 0 | -5.3e-13 | 2.1 |
| 24 | 388188 (2006 DP14) | 0.306 | 0.7761 | 1.365 | 20.2 | 527 | 4 | -3.9e-14 | 4.4 |
| 25 | 468540 (2006 MD12) | 0.331 | 0.6052 | 0.8386 | 20.1 | 342 | 0 | -2.8e-14 | 9.4 |
| 26 | 364136 (2006 CJ) | 0.166 | 0.7549 | 0.6766 | 20.1 | 629 | 8 | -3.2e-14 | 23.7 |

## Notes for the decision

* **Phaethon (3200)** is active near perihelion (dust release). Its non-gravitational acceleration may
  not be pure Yarkovsky, which matters for the A₂ validation of NEA-004.
* **(139359) 2001 ME1** and **(452639) 2005 UY6** have SBDB A₂ values several times larger than the
  rest (−2.4×10⁻¹³ and −5.3×10⁻¹³ au/d²). They may be weakly constrained or not Yarkovsky-dominated.
  Their 1PN advance is also the smallest (1.4 and 2.1 ″/cy).
* **Plan candidates the rule drops:** (5786) Talos, (155140) 2005 UD and (394130) 2006 HY51 have no
  A₂ in SBDB. (66391) Moshup and (137924) 2000 BD19 pass. Moshup is a binary system; its
  heliocentric orbit is that of the barycentre.
* **Largest relativistic signal:** (137924) 2000 BD19 at 26.8 ″/cy, (364136) 2006 CJ at 23.7 ″/cy,
  and (66391) Moshup at 22.1 ″/cy.
* **Arcs:** 26 of 26 have at least 20 years; 6 have more than 30 years.

## Other data products checked for B1

**Star-catalogue debiasing table (Farnocchia et al. 2015).** The JPL SSD public file area holds two
versions:
* `https://ssd.jpl.nasa.gov/ftp/ssd/debias/debias_2014.tgz`: 7,719,973 bytes, Last-Modified
  2014-06-11, by its date and name the Farnocchia et al. 2015 table;
* `https://ssd.jpl.nasa.gov/ftp/ssd/debias/debias_2018.tgz`: 9,852,628 bytes, Last-Modified
  2023-03-01, the later Gaia-era table (Eggl et al. 2020, Icarus 339); provenance confirmed from its README below.

The same directory returned 404 during B1; on 2026-12-24 it answers 200. No terms
are stated on the file browser or the SSD API pages, the same open item as the other JPL products.

Following the founder's decision, `debias_2018.tgz` was downloaded on 2026-12-24 as a dated snapshot
(`jpl-debias-2018`, SHA-256 `288132ce…ea6c`, signed off by the founder 2026-12-24) and its provenance confirmed
from the archive's own README, read as text in an empty scratch directory. The archive holds
`README.txt`, `bias.dat` and `tiles.dat`. The README cites Eggl et al. (2020, Icarus); `bias.dat`
declares `BIAS_VERSION= 3.0 (September 21, 2018)`, a HEALPix grid with NSIDE 64 (49,152 tiles),
corrections for 26 star catalogues with respect to Gaia-DR2, and a 2023-03-01 update that corrected
the UCAC-5 catalogue code from W to Y (W is Gaia-DR3). Gaia-DR1, ACT, Tycho-2 and UCAC-5 are not
debiased. `debias_2014.tgz` (Farnocchia et al. 2015) is named for comparison only and not pinned.

**ESA NEOCC.** The NEOCC terms page (`https://neo.ssa.esa.int/terms-conditions`) defers to ESA's
general terms (`https://www.esa.int/Services/Terms_and_conditions`, read 2026-12-24). Those grant
downloading and copying "for users' personal non-commercial use". They also say ESA "does not grant
the right to resell or redistribute … or to compile or create derivative works", and that publishing,
reproducing or distributing content needs "prior written authorisation". Publishing NEOCC A₂ values
as vector rows, or citing them in the technical report beyond a reference, therefore needs ESA's
written authorisation. No NEOCC data has been downloaded. Robots.txt disallows only `/contact-us` and
`/search` for general agents.

**MPC observations.** Fetched on 2026-12-24 from the Observations API (`get-obs`, one designation per
request, ADES 2022 XML, a generic User-Agent and at least 3 s between requests) as 26 dated snapshots
`mpc-obs-<designation>` (20,926,074 bytes in all, from 134,600 bytes for (491007) 2011 GL62 to 5,311,128
bytes for Phaethon's 9,608 observations), signed off by the founder 2026-12-24. Download-only, never committed or redistributed,
credit "the IAU Minor Planet Center" (ADR-0022 D-3, D-7). Four objects already carry X05 (Rubin)
observations: (747011) 2012 PG6 (37), (217837) 2001 LC (19), (247517) 2002 QY6 (2) and (437844)
1999 MN (2); X05 ranks only (D-4).
