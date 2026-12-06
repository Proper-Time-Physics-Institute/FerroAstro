<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

## 📓 Journal #15: cause found, opt-in term merged (PR #72) (2026-11-23)

*(Archived 2026-12-06 from the comment posted on issue #42 on 2026-11-23,
https://github.com/Proper-Time-Physics-Institute/FerroAstro/issues/42#issuecomment-7093641278, where it was
headed "📓 Journal" without a number; the text below is that comment's, unchanged.)*

**Cause.** FerroAstro integrated with a constant solar GM, while DE440 lets it decrease slowly (header constant `GMSDOT` = −9e-14). Light-time and the asteroid set were ruled out as causes.

**Measured** (353 bodies, 10 years against `de440.bsp`, rustc 1.99.0, maximum heliocentric residual):

| | Mercury | Venus |
|---|---|---|
| Constant solar GM | 85.79 m | 46.62 m |
| GM_sun(t), reference epoch J2000 | 0.71 m | 3.00 m |

**Convention is inferred.** No public JPL document states the formula, the unit or the reference epoch. The DE440 paper (Park et al. 2021) does not mention the term; the file's comment block lists only the constant. JPL IOM 335N-20-01 describes "(dMS/dt)/MS, from J2000" for the lunar-ranging software, which is indirect support. With JDEPOC as the reference epoch the residual gets worse (102 m). OI-04 is amended and stays open.

**What merged.** `SolarGmVariation`, off by default, with a data-tier test at pre-registered bounds (Mercury ≤ 1.0 m, Venus ≤ 5.0 m). New requirement PHY-023 (`draft`). Decision record: #70.

**Still open.**
- Mars's along-track residual goes from +14 m to +52 m with the term on. The shift is consistent with the term; it exposes a separate Mars error whose cause is not measured.
- The outer planets are still off (Saturn 587 m at 30 years, OI-24).
- No scenario or CLI switch for the term yet.
