<!-- SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# CLK error model: closed forms, magnitudes and accuracies (ADR-0023 step C1)

**Status.** This note is pre-registration for CLK-001, CLK-002 and CLK-008. No CLK code exists yet, and no requirement is marked verified. Every number below is a row of [`tests/vectors/clk.toml`](../../tests/vectors/clk.toml). Each `analytic` row is a closed form of the `defined` and `measured` rows, evaluated in 40-digit arithmetic by [`tools/clk_error_model.py`](../../tools/clk_error_model.py). `tools/tests/test_clk_error_model.py` checks every value against its closed form and checks the cross-checks.

**What C1 replaces.** The magnitudes in [ADR-0023](../adr/0023-iss-clock-comparison-viewer.md) §1 and §2 are the maintainer's first-order estimates. This note replaces each one with a value derived from a cited source. §7 compares the two, and §8 resolves the entry checks for the ADR's sources [4] and [6].

**How the sources were read.**
- All sources were accessed on 2026-12-27. Each PDF was read as text, and its SHA-256 is recorded in the vector's citation.
- No source code was read: no SGP4 code in any language (in particular not Appendix F of AIAA 2006-6753), no Orekit, no SOFA.
- Station coordinates and heights are **not** registered (founder decision Z-3). They wait on the C3 terms check (§2.5).

**Units and conventions.**
- A rate is the fractional quantity dτ/dt − 1. It is dimensionless; "per day" multiplies it by 86 400 s.
- U is the Earth's potential, taken as a positive depth.
- x = GM/(r c²).
- The reference orbit (`CLK-IN-ISS-R`, `-INC`, `-ECC`) is the ADR's evaluation point: circular, r = 6 798 km, i = 51.64°, e = 5×10⁻⁴. It is not an observed ISS state.

## 1. Framework and inputs

The framework is IERS Conventions (2010) ch. 10 [IERS]:
- **Eq. (10.7):** for a clock A in the GCRS, dτ_A/dTCG = 1 − (v_A²/2 + U_E(x_A))/c².
- **Eq. (10.6)** adds the external tidal terms.
- **Eqs. (10.8)/(10.9)** are the same expressions against TT: dτ_A/dTT = 1 + L_G − (v_A²/2 + U_E)/c².
- **The ground clock** uses W = W0 − g H. Blanchet et al. 2001 eq. (4) writes it in this form.

The constants come from IERS 2010 Table 1.1 (TN36 p. 18):
- c;
- GM_E = 3.986004418×10¹⁴ m³/s²;
- a_E = 6 378 136.6 m;
- J2 = 1.0826359×10⁻³;
- L_G = 6.969290134×10⁻¹⁰ (defining);
- W0 = 62 636 856.0 m²/s²;
- GM_Sun and the Moon–Earth mass ratio;
- the ERA rate.

Other inputs and their sources:
- the IAG 2015 W0 (62 636 853.4 m²/s²): Sánchez et al. 2016, adopted in the 2017 update of ch. 1;
- GRS80 normal gravity: Moritz 2000, p. 131;
- the Mendes–Pavlis constants: IERS ch. 9, eqs. (9.3)–(9.5), 2013 update;
- the ELT wavelength of 532 nm: Schreiber et al. 2009, p. 2;
- lower bounds on the Moon and Sun distances: the NSSDC fact sheets.

## 2. Clock-rate terms

### 2.1 Velocity, monopole and their sum (circular orbit)
With v² = GM/r:

| Row | Closed form | Value | Per day |
|---|---|---|---|
| `CLK-ISS-VEL-RATE` | −x/2 | −3.26201×10⁻¹⁰ | −28.1838 µs |
| `CLK-ISS-POT-GEOID-RATE` | L_G − x | +4.45271×10⁻¹¹ | +3.84714 µs |
| `CLK-ISS-NET-TT-RATE` | L_G − (3/2)x | −2.81674×10⁻¹⁰ | −24.3366 µs |
| `CLK-ISS-TCG-RATE` | −(3/2)x | −9.78603×10⁻¹⁰ | — |

**Accuracy.** These are closed forms, so the tolerance is 10⁻⁹ relative (printing and order of operations). The physical accuracy of the engine's outputs is the orbit-error propagation of §6. The monopole is exact for the monopole field. The J2 part is separated out in §2.3.

### 2.2 Neglected orders and the W0 choice
- **c⁻⁴ terms (`CLK-ISS-C4-NEGLECTED`).** The circular Schwarzschild rate is (1 − 3x)^½ = 1 − (3/2)x − (9/8)x² − …. The neglected term at the ISS is (9/8)x² = 4.79×10⁻¹⁹. IERS 2010 §10.1 (p. 153) finds the c⁻² framework sufficient at present clock accuracies.
- **W0 (`CLK-W0-LG-DIFF-RATE`).** L_G stays defining. The difference between the IERS 2010 and IAG 2015 values of W0, divided by c², is 2.893×10⁻¹⁷.
- **L_G identity (`CLK-LG-FROM-W0`).** W0/c² reproduces L_G to its printed digits.

### 2.3 J2
On a circular orbit, sin φ = sin i sin u. The orbit mean of P2(sin φ) is (3/4) sin² i − 1/2 = −0.0388587 (`CLK-J2-P2-MEAN`).

- **Potential term, secular part (`CLK-J2-POT-SECULAR-RATE`).** The J2 part of U_E is −(GM/r) J2 (a_E/r)² P2. Its contribution to the rate, averaged over the orbit, is x J2 (a_E/r)² ⟨P2⟩ = −2.41608×10⁻¹⁴. This is the secular part of the CLK-002 J2 output.
- **Speed part, by the virial theorem (`CLK-J2-SPEED-SECULAR-RATE`, `-TOTAL-SECULAR-RATE`).**
  - For bounded motion, ⟨d(r·v)/dt⟩ = 0, so ⟨v²⟩ = ⟨r·∇V⟩.
  - The J2 potential energy V_J2 = GM J2 a_E² P2/r³ scales as r⁻³, so ⟨v²⟩ = ⟨GM/r⟩ − 3⟨V_J2⟩.
  - The mean rate is therefore −(3/2)⟨GM/r⟩/c² + (5/2)⟨V_J2⟩/c². The J2 speed part is −3.62412×10⁻¹⁴, and the total is −6.04021×10⁻¹⁴ (−5.219 ns/day).
  - The relation holds exactly at c⁻², with ⟨GM/r⟩ as the reference.
  - **How C5 uses it.** The secular rows are closed forms at the reference circular orbit, at 10⁻⁹ relative. On an integrated J2 orbit the secular rates differ from them by about 1–3 %: an independent check found +1.3 % and +2.8 %, from the J2 change of the mean radius and from averaging. So C5 does not compare its integrated orbit with these rows. It checks the virial identity ⟨v²⟩ = ⟨GM/r⟩ − 3⟨V_J2⟩ on its own per-term outputs instead.
- **Ashby's form (`CLK-J2-SECULAR-ASHBY85-RATE`).**
  - Ashby 2003 eq. (85) gives −(7/2)(GM/(a c²)) J2 (a_E/a)² (1 − (3/2) sin² i) = −1.69126×10⁻¹³.
  - Its reference is the perturbation-theory a0, not ⟨GM/r⟩. The two rows are the same physics with different reference quantities and are not interchangeable.
- **Periodic part of the potential term (`CLK-J2-POT-PERIODIC-RATE-AMP`, `-AMP`).**
  - P2 = ⟨P2⟩ − (3/4) sin² i cos 2u.
  - The rate amplitude is 2.86719×10⁻¹³.
  - Integrated at frequency 2n, the amplitude is 0.127271 ns.
- **The J2 periodic clock term: three quantities.** All three are twice-per-orbit (2u) amplitudes of an integrated offset. Each row carries a 5 % tolerance.
  - **A, the whole J2 clock term (`CLK-J2-PERIODIC-TOTAL-AMP`).** This is τ − t itself: the potential term plus the J2 short-period change of r and v. Ashby 2003 eq. (89) gives √(GM/a³) J2 a_E² sin² i/(2c²), which is 0.169695 ns at the reference orbit.
  - **B, the conventional correction on the perturbed orbit (`CLK-J2-RV-TERM-AMP`).** The −2r·v/c² term of IERS eq. (10.11), evaluated on the J2-perturbed orbit, has a 2u part of 2A = 0.339390 ns, in antiphase with A. The factor 2 is taken from the numerical check below. It is not derived in closed form here.
  - **C, what a receiver applying only (10.11) still needs (`CLK-J2-RESID-AFTER-RV-AMP`).** This is the clock offset minus −2r·v/c², so C = A + B = 3A = 0.509084 ns. It is the quantity of Kouba 2004, as given by Formichella et al. 2021 eq. (6).
  - **No conflict.** Kouba/Formichella and Ashby describe different quantities (C and A). The first draft of this note called them conflicting; that was wrong.
  - **Numerical check.** A scratch RK4 integration (J2 field, 5 s step, two days, from a circular osculating start; not committed and not evidence) fitted A = 0.1686 ns, B = 0.3404 ns and C = 0.5089 ns at 2u. An independent check gave the same three numbers.
  - **What C5 compares.** C5 compares like with like: A against the J2 2u part of its own clock offset, and C against that offset minus −2r·v/c².
  - The same scratch run gave −6.197×10⁻¹⁴ against the virial −6.212×10⁻¹⁴, a difference of 0.25 %. That is consistent with the orbit-level differences above.
  - IERS 2010 §10.2 (p. 155) warns that for LEO the J2 term is important. It says eq. (10.11) "may be significantly in error", and that Eq. (10.9) must be integrated numerically with J2. That is what CLK-001 requires.

### 2.4 Eccentricity
IERS 2010 eq. (10.10) gives Δτ = −(2/c²)√(a GM) e sin E. The amplitude at e = 5×10⁻⁴ is 0.579186 ns (`CLK-ISS-ECC-AMP`). The tolerance is 10⁻³, because the next order is e² and the row is compared on integrated orbits.

### 2.5 Station height (heights pending C3)
- **Coefficient (`CLK-HEIGHT-RATE-PER-KM`).** The ground clock runs at 1 + L_G − W/c² with W = W0 − g H. The coefficient is g/c² per km, with g the mid-latitude GRS80 normal gravity: 1.09109×10⁻¹³ per km, or 9.42705 ns/day per km.
- **Tolerance.** ±0.3 % covers the latitude range of the stations and the free-air gradient.
- **Heights.** Per-station heights are derived from the same ILRS and ITRF2020 coordinates that Z-3 gates. They are therefore **pending C3** and registered nowhere. The ADR's figures (Wettzell ≈ 0.6 km, Grasse ≈ 1.3 km) are not re-registered here.

### 2.6 Sun and Moon tides
- **The bound.** The tidal potential of body b is GM_b r² P2(cos ψ)/d³, the leading term of eq. (10.6). P2 lies between −1/2 and 1, so |U_tidal(ISS) − U_tidal(ground)| ≤ Σ GM_b (r_s² + r_g²/2)/d_b³.
- **Value (`CLK-TIDAL-RATE-BOUND`).** With the Moon at no closer than 356 000 km and the Sun at no closer than 1.47×10¹¹ m, the bound is 1.114×10⁻¹⁶.
- **Integrated.** The ISS part varies at the orbital period, so its periodic part integrates to below 10⁻¹⁶ × 885 s ≈ 0.1 ps.
- **The ground clock's semidiurnal term (`CLK-TIDAL-GROUND-SEMIDIURNAL-AMP`).**
  - The semidiurnal part of P2 at the ground has amplitude at most 3/4.
  - It is integrated at the M2 frequency: period 0.5175251 d (IERS Table 5.1b), the lower of the M2 and S2 frequencies.
  - The bound on the offset amplitude is 0.363 ps.
- **The ISS's orbit-mean tidal potential (`CLK-TIDAL-ISS-MEAN-RATE-BOUND`, `-DAY-BOUND`).** Over a circular orbit, ⟨P2(cos ψ)⟩ = (3/4) sin² γ − 1/2, with γ the angle between the body and the orbit normal.
  - That mean is not zero, so the ISS term has a secular part while the geometry holds.
  - The bound is |⟨P2⟩| ≤ 1/2, giving 3.87×10⁻¹⁷, or 3.34 ps/day. An independent check with mean distances found about 2.8×10⁻¹⁷ (2.4 ps/day).
- **Against the ELT level.** Both terms are below the 5 ps single-pass ELT level and go into the neglected-terms table. The secular one accumulates over a day, so the table states it per day.

## 3. Cross-checks
| Closed form | Checked against | Result |
|---|---|---|
| `CLK-GPS-ROT-FIRST-ORDER` = 38.5412885 µs/day | `PHY022-GPS-ROT-S` = 38.54129 ± 1×10⁻⁵ | inside: the first-order and exact rates differ by O(U²) ≈ 3×10⁻⁹ µs/day |
| `CLK-GPS-REST-FIRST-ORDER` = 38.4373115 | `PHY022-GPS-REST-S` = 38.43731 ± 1×10⁻⁵ | inside |
| `CLK-GALILEO56-ECC-AMP` = 380.691398 ns | `PHY022-GALILEO56-PERIODIC-S` = 380.6914 | inside |
| `CLK-GPS-ECC-COEFF` = 4.442807×10⁻¹⁰ s/m^½ | Ashby eq. (39): 4.4428×10⁻¹⁰ | inside |
| `CLK-GPS-RATE-VS-TT` = +4.46457×10⁻¹⁰ (dτ/dTT − 1: the GPS clock runs fast) | the negative of Ashby eq. (35), +4.4647×10⁻¹⁰ (a = 26 561.6 km implied) | inside 3×10⁻¹⁴ |
| `CLK-ISS-VEL-RATE-AT-SAVALLE` = −3.29588×10⁻¹⁰ (350 km) | Savalle et al. eq. (5): −3.3×10⁻¹⁰ | inside 7×10⁻¹² |
| `CLK-LINK-SHAPIRO-ZENITH-AT-BLANCHET` = 1.800 ps (400 km) | Blanchet et al. p. 3: 2 ps | inside 0.5 ps |
| `CLK-LINK-SHAPIRO-HORIZON-AT-BLANCHET` = 10.42 ps (400 km) | Blanchet et al. p. 3: 11 ps | inside 1 ps (5 % low) |
| `CLK-ISS-POT-GEOID-RATE-AT-BLANCHET` = 4.2615×10⁻¹¹ (400 km) | Blanchet et al. eq. (18): 4.6×10⁻¹¹ | **order of magnitude only**, inside 1×10⁻¹¹ (8 % low) |

**How the published values are held.**
- The six `CLK-LIT-*` rows quote printed values. ADR-0004 has no kind for a published value, so they carry `kind = "analytic"`; the `clk.toml` header documents the convention.
- The generator selects them through its `LITERATURE` registry, not by their id. It evaluates each matching closed form at the paper's own inputs (`CLK-IN-H-BLANCHET` = 400 km, `CLK-IN-H-SAVALLE` = 350 km, both taken above a_E).

**Blanchet's Einstein term is not a confirmation.**
- At the paper's 400 km, L_G − GM/(rc²) = 4.26×10⁻¹¹. That is 8 % below the printed 4.6×10⁻¹¹.
- The paper's convention could not be identified. U_E without the rotation term, at the equator or the pole, gives 4.1–4.3×10⁻¹¹, and the paper's own U_B/c² = 6.9×10⁻¹⁰ and U_A/c² = 6.5×10⁻¹⁰ give 4×10⁻¹¹ at its two-digit rounding.
- The row is therefore an order-of-magnitude check with a tolerance of 10⁻¹¹ (22 %).
- **Correction to the first draft.** It compared Blanchet's value at the 420 km reference orbit and called it a confirmation. The agreement came from the altitude difference.

## 4. Link terms

### 4.1 Synthetic geometry
- **Station:** on a sphere of radius a_E.
- **ISS:** in the same plane at r. The equatorial plane gives the largest Sagnac term.
- **Low elevation:** `CLK-IN-ELEV-LOW` = 10°. This is a labelled evaluation point, not a mask. No ELT elevation mask was found in any source read; Schreiber et al. 2013 mention only "ranging elevation masks" in general. The mask stays an entry check for C2.

| Row | Zenith | 10° | 0° |
|---|---|---|---|
| range ρ (`CLK-LINK-RHO-*`) | 419.863 km | 1 492.23 km | (2 352 km) |
| one-way light time (`-LT-*`) | 1.40051 ms | 4.97753 ms | — |
| Sagnac ω·(x_g×x_s)/c² (`-SAGNAC-*`) | 0 | 7.60488 ns | 12.1718 ns |
| Shapiro, one way (`-SHAPIRO-*`) | 1.88626 ps | 6.73053 ps | 10.6776 ps |

### 4.2 The two-way midpoint and what cancels
**The ELT measurement.**
- The ELT forms τ_g − τ_s = (t_start + t_stop)/2 − t_space + τ_rel + τ_atm + τ_geom (Cacciapuoti et al. 2024, eq. (1); Schlicht et al. 2011, slide 7).
- In the language of Blanchet et al. 2001 this is eq. (11), the two-way time transfer, with the transponder delay t_AA′ = 0. The ELT reflects instantaneously, as their T2L2 footnote says.
- So the offset is half the difference of the up and down legs.

**Each leg.** Blanchet eq. (6) writes a leg as T = D/c + D·v_B/c² + O(c⁻³) + Shapiro. Here D is the "instantaneous" separation at emission and v_B is the receiver's velocity.

**The difference of the legs.**
- On the up leg the receiver is the ISS. Its term D·v_s/c² is the per-leg satellite-motion term, bounded by ρ v_s/c² = 127.137 ns at 10° (`CLK-LINK-SAT-MOTION-GROSS`).
- Blanchet notes that this term "can amount to 200 ns at low elevation".
- The down leg starts at the reflection. Its D is longer than the up leg's by the ISS's range change during the up flight, ρ̇ρ/c. That cancels the up leg's satellite term.
- What is left is the ground-velocity term of the down leg, D·v_g/c² = ω·(x_g × x_s)/c². That is the Sagnac row.

**What this means.**
- The satellite-motion contribution to the midpoint is zero at c⁻² (`CLK-LINK-SAT-MOTION-NET` = 0). The c⁻³ residual is bounded by the 5 ps Blanchet gives for the c⁻³ Sagnac term at low elevation.
- ADR-0023 §1 listed a "motion during the round trip ρρ̇/c²" of 0.11–0.16 µs as a term that "must be modelled". In the midpoint formula it cancels. Counted as well as the Sagnac term, it would be counted twice.
- CLK-002's definition of the link-correction sum is reworded in this PR accordingly. The one-way sizes stay outputs.

### 4.3 Shapiro in the midpoint
- The one-way Shapiro delay of eq. (5) is the same on both legs, to the change of geometry over the 2ρ/c between them.
- Half that change, bounded by |dS/dρ| v ρ/c, is 1.73×10⁻⁴ ps at 10° (`CLK-LINK-SHAPIRO-NET-BOUND`).
- The ADR's 2–9 ps is the one-way size. It is right as a one-way size, and negligible in the transfer.

### 4.4 Troposphere
- **Zenith delay (`CLK-LINK-TROPO-ZENITH`).** The Mendes–Pavlis zenith hydrostatic delay at 532 nm (IERS eqs. (9.3)–(9.5)), at standard pressure, latitude 45° and sea level, is 2.449 m, that is 8.16765 ns.
- **Asymmetry between the legs (`CLK-LINK-TROPO-ASYM-LOW`).** With a 1/sin E mapping, the slant delay changes by d/dt[τ_z/sin E] over the 2ρ/c between the legs. Half of that, at 10°, is 2.437 ps. It uses the elevation rate of the overhead pass, the largest rate at that elevation, so it is the largest asymmetry of any pass.
- **Against the ADR.** The ADR's ≈ 1 ps used (ρ̇/c)τ_trop. Its order was right; its value was a factor 2.4 low.
- **The engine's mapping.** The engine will use the IERS mapping function, not 1/sin E.

### 4.5 ELT performance (context, not a vector)
- ELT's stated accuracy is 50 ps, with clock-comparison stability of 4 ps per pass and 7 ps at 10⁶ s (Schlicht et al. 2011, slide 10; Prochazka et al. 2014, p. 1; Cacciapuoti et al. 2024, p. 5).
- Schreiber et al. 2009 give 25 ps one-way as the prospect, and "about 100 ps" for the SLR link.
- Every link term above is either larger than 5 ps and modelled (Sagnac, troposphere zenith delay), or bounded below 5 ps (the net satellite motion, Shapiro and the tropospheric asymmetry).

**The detector field of view, for C2.** The sources disagree:
- Schreiber et al. 2009 (p. 3): "approx. 1 radian at about 400 km altitude";
- Schreiber et al. 2013 (p. 2): "more than 120 degrees".

The 120° wording of the 2010 EFTF paper was seen only on a secondary index page and is not verified.

## 5. SGP4's published accuracy
No study comparing ISS TLEs with a precise ISS orbit was found. The registered values are LEO figures from three papers:

| Row | Value | Source | Tolerance |
|---|---|---|---|
| `CLK-SGP4-EPOCH-ERR` | 1 000 m | Vallado, Bastida Virgili & Flohrer 2013, Conclusions: "LEO orbits seemed to have about a 1 km epoch uncertainty"; largest along track | ±50 % |
| `CLK-SGP4-GROWTH` | 1 500 m/day | Levit & Marshall 2011, §3: "typical growth of 1,500 m/day for TLE's propagated with SGP4" | ±100 % |
| `CLK-SGP4-SIGMA-RADIAL` / `-ALONG` | 102 m / 471 m | Flohrer et al. 2009, Table 1 (LEO, 2008-01-01) | ±10 % |

**Limits of these figures.**
- Levit & Marshall's objects are higher than the ISS (perigees of 800 km and above). Drag at 420 km can make the ISS growth larger, which is why the tolerance is ±100 %.
- The ADR's "a few km/day" sits at the top of that band.
- Vallado & Cefola 2012 (IAC-12.C1.6.12) and Hoots, Schumacher & Glover 2004 were not accessible, and are not cited for numbers.

**Fit weights.** One weight for the whole arc, as ADR-0023 §2 asks, comes from `CLK-SGP4-EPOCH-ERR`.

## 6. Fit error budget and window edges
Over the one-day arc there are N = T n/2π = 15.4893 orbits (`CLK-FIT-N-ORBITS`).

- **Fitted semi-major axis (`CLK-FIT-DA`).** One day of SGP4 drift dL = 1.5 km gives δa = dL/(3πN) = 10.275 m. The secular rate error is (3/2)GM δa/(a²c²) = 1.479×10⁻¹⁵ (`CLK-FIT-SECULAR-RATE-ERR`), or 0.128 ns/day.
- **Drag inside the arc.**
  - Over the arc, Δs = (3/4) n ȧ T². This is 3.64957 km at 50 m/day and 21.8974 km at 300 m/day (`CLK-FIT-DRAG-DS-*`). The decay rates are the ADR's evaluation points, not citations.
  - The best linear fit to t² on [0, T] leaves T²/6 at the ends (`CLK-FIT-RESID-END-FACTOR`) and T²/(6√5) RMS (`-RMS-FACTOR`).
  - The end residuals are therefore 0.608 km and 3.650 km.
- **Position error at the arc end (`CLK-FIT-EPS-END-*`).** ε = √((ε0 + gT)² + (Δs/6)²) is 2.573 km at typical activity and 4.424 km near solar maximum.
- **Radial share (`CLK-FIT-RADIAL-FRACTION`).** The radial share is σ_U/σ_V = 0.2166 from Flohrer et al. The ADR's "about ten times smaller" becomes about 4.6 times.
- **Window edge, as a function of Ė (`CLK-WINDOW-EDGE-*`).**
  - **Form.** At the low elevation, δt(Ė) = √(A² + (B/Ė)²), with A = δs/v and B = δh/ρ.
    - At the arc end, typical activity: A = 0.3360 s and B = 3.734×10⁻⁴ rad (`-ALONG-TYPICAL`, `-RADIAL-TYPICAL`).
    - Near solar maximum: A = 0.5777 s and B = 6.420×10⁻⁴ rad.
  - **Ė depends on the pass.** The sub-satellite point moves at n − ω, and the station is a cross-track angle β = θ(E_culm) from the track, so cos θ = cos β cos α.
    - The **overhead** pass (β = 0) gives the **largest** Ė at a given elevation: 1.835×10⁻³ rad/s at 10° (`CLK-LINK-ELEV-RATE-LOW`). It is therefore the **smallest** edge error, not a conservative one.
    - Lower culminations give smaller Ė, tending to 0 as the culmination approaches 10°.
    - At the stated minimum culmination `CLK-IN-CULM-MIN` = 20°, Ė = 1.385×10⁻³ rad/s (`CLK-LINK-ELEV-RATE-CULMMIN`).
  - **Registered values at the arc end:**

    | Pass | Typical activity | Near solar maximum |
    |---|---|---|
    | Overhead (`-TYPICAL`, `-HIGH`) | 0.393 s | 0.675 s |
    | Culminating at 20° (`-TYPICAL-CULMMIN`, `-HIGH-CULMMIN`) | 0.431 s | 0.741 s |

    An independent check found 0.605 s for a 12° culmination and 0.771 s for 11° (typical activity).
  - **What the ADR's ±0.5 s covers.** It holds at typical activity, at the arc end, for passes culminating above 14.08° (`CLK-WINDOW-CULM-HALF-SECOND-TYPICAL`). It does **not** hold:
    - for lower passes, whose edge error grows without bound as the culmination approaches the low elevation;
    - near solar maximum, where even the overhead pass gives 0.675 s.
  - **What the runs and the page do.** Each run computes its own δt per pass from its residual and its pass geometry (CLK-008, CLK-004). The page shows that per-pass value, not a single ±0.5 s.
  - **Correction to the first draft.** It called the overhead pass "the conservative one" and said ±0.5 s "holds over the whole day". Both were wrong for low passes. ADR-0023 itself is left unchanged; this note records the correction.
- **Periodic clock error (`CLK-ACC-PERIODIC-AMP`).** At the arc end, typical activity, (v δs + 2GM δr/(r² n))/c² = 0.314 ns.
- **Sensitivities (`CLK-SENS-*`).** These are the ADR's partial derivatives: 9.597×10⁻¹⁴/km, 1.919×10⁻¹³/km, 1.440×10⁻¹³/km and 8.520×10⁻¹⁴ per m/s.

## 7. ADR estimates against the pre-registered values
"Off" marks a ratio above 2 in either direction.

| Term | ADR-0023 estimate | C1 value (row) | Source | Tolerance | |
|---|---|---|---|---|---|
| Velocity | −3.26×10⁻¹⁰, −28.2 µs/d | −3.26201×10⁻¹⁰, −28.1838 µs/d | IERS (10.7) | 1e-9 rel | |
| Monopole vs geoid | +4.45×10⁻¹¹, +3.85 µs/d | +4.45271×10⁻¹¹, +3.84714 µs/d | IERS (10.9) | 1e-9 rel | |
| Net vs TT | −2.82×10⁻¹⁰, −24.3 µs/d | −2.81674×10⁻¹⁰, −24.3366 µs/d | IERS (10.9) | 1e-9 rel | |
| J2 potential, secular | ≈ −2.5×10⁻¹⁴ (≈ 2 ns/d) | −2.41608×10⁻¹⁴ | IERS (10.7) | 1e-9 rel | |
| J2 speed, secular | ≈ 3×10⁻¹³ (≈ 25 ns/d) | −3.62412×10⁻¹⁴ (virial); total −6.04×10⁻¹⁴ (−5.22 ns/d); Ashby (85) form −1.69×10⁻¹³ | virial; Ashby (85) | 1e-9 rel | **off** (×8 against the virial form, ×1.8 against Ashby's total) |
| J2 periodic | ±3×10⁻¹³; 0.1–0.5 ns | 2.86719×10⁻¹³; 0.127 ns (potential); A = 0.170 ns (whole term), C = 0.509 ns (after −2r·v/c²) | Ashby (89); Kouba/Formichella | 1e-9 rel; 5 % | |
| Eccentricity | ≈ 0.6 ns | 0.579186 ns | IERS (10.10) | 1e-3 rel | |
| Station height | 7×10⁻¹⁴–1.4×10⁻¹³; 6–12 ns/d | 9.42705 ns/d per km; heights pending C3 | IERS (10.9), Moritz | 0.3 % | |
| Tides | ≲ 10⁻¹⁶ | ≤ 1.114×10⁻¹⁶; ground semidiurnal ≤ 0.363 ps; ISS orbit mean ≤ 3.87×10⁻¹⁷ (3.34 ps/day) | IERS (10.6), Table 5.1b | 1e-9 rel | |
| c⁻⁴ | < 10⁻¹⁸ | 4.79×10⁻¹⁹ | PHY-022 (c) | 1e-9 rel | |
| W0 choice | 2.9×10⁻¹⁷ | 2.893×10⁻¹⁷ | IERS, Sánchez 2016 | 1e-9 rel | |
| Light time | 1.4–7 ms | 1.401 ms (zenith), 4.978 ms (10°) | Blanchet (5) | 1e-9 rel | |
| Motion asymmetry | 0.11–0.16 µs, "must be modelled" | 0 net (127 ns per leg at 10°) | Blanchet (6), (11) | 5 ps abs | **off**: it cancels |
| Sagnac | up to ≈ 10 ns | 7.605 ns (10°), 12.17 ns (0°) | Blanchet (6), Ashby (7) | 1e-9 rel | |
| Shapiro | 2–9 ps | 1.886 / 6.731 / 10.68 ps one way; < 2×10⁻⁴ ps net | Blanchet (5) | 1e-9 rel | |
| Troposphere | ≈ 8 ns zenith; asymmetry ≈ 1 ps | 8.168 ns; 2.437 ps at 10° | IERS (9.3)–(9.5) | 1e-9 rel | **off** (asymmetry ×2.4) |
| SGP4 epoch | ≈ 1 km | 1 000 m | Vallado et al. 2013 | ±50 % | |
| SGP4 growth | a few km/day (≈ 3) | 1 500 m/day | Levit & Marshall 2011 | ±100 % | (×2) |
| Fitted δa | ≈ 20 m | 10.275 m | §6 | 1e-9 rel | (×1.95, from the growth) |
| Secular rate error | ≈ 3×10⁻¹⁵ | 1.479×10⁻¹⁵ | §6 | 1e-9 rel | (×2.0) |
| Radial/along-track | ≈ 0.1 | 0.2166 | Flohrer et al. 2009 | 1e-9 rel | **off** (×2.2) |
| Elevation rate near mask | ≈ 3×10⁻³ rad/s | 1.835×10⁻³ at 10°, overhead (the maximum); 1.385×10⁻³ for a 20° culmination | geometry | 1e-9 rel | |
| Arc-end error | 4 km / 5.4 km | 2.573 / 4.424 km | §6 | 1e-9 rel | |
| Window edge | ±0.5 s (0.55 at end); 0.7 s | overhead 0.393 / 0.675 s; 20° culmination 0.431 / 0.741 s; ±0.5 s only above a 14.08° culmination at typical activity | §6 | 1e-9 rel | not a whole-day bound |
| Periodic clock error | ≈ 0.3 ns | 0.314 ns | §6 | 1e-9 rel | |

## 8. Entry checks for ADR-0023 sources [4] and [6]
**[4] ELT papers.** Exact references:
- A. Schlicht, U. Schreiber, I. Prochazka, L. Cacciapuoti, "The European Laser Timing Experiment (ELT) and Data Centre (ELT-DC)", Proc. 17th Int. Workshop on Laser Ranging, Bad Kötzting, 16–20 May 2011, Mitteilungen des BKG vol. 48 (2012). The slides, session 13, are titled "The European Laser Timing Experiment and Data Centre". The proceedings PDF itself was not reachable; the full reference is from Schlicht et al. 2016 (ILRS 20th workshop, paper 74).
- U. Schreiber, J. Kodet, A. Schlicht, I. Prochazka, J. Eckl, G. Herold, "European Laser Time Transfer (ELT) and Laser Safety for the ISS", ILRS 18th Workshop, Fujiyoshida 2013, paper 13-0218.
- K. U. Schreiber, I. Prochazka, P. Lauber, U. Hugentobler, W. Schäfer, L. Cacciapuoti, R. Nasca, "The European Laser Timing (ELT) experiment on-board ACES", Proc. 2009 IEEE IFCS joint with the 22nd EFTF, pp. 594–599, doi:10.1109/FREQ.2009.5168251. This is the 2009 IFCS paper. Its first author is Schreiber, not Procházka as ADR-0023 [13] says.
- I. Prochazka, J. Kodet, J. Blazej, U. Schreiber, L. Cacciapuoti, "Development of the European Laser Timing instrumentation for the ACES time transfer using laser pulses", EFTF 2010, doi:10.1109/EFTF.2010.6533651. This is the likely source of the 120° wording; C2 checks it against the primary text.
- I. Prochazka, J. Kodet, J. Blazej, K. U. Schreiber, J. Eckl, "Calibration of SLR System Delays for the European Laser Timing Reaching 20 ps Accuracy", ILRS 19th Workshop, Annapolis 2014, paper 3006.

**[6] SYRTE modelling.** Exact references:
- E. Savalle, C. Guerlin, P. Delva, F. Meynadier, C. le Poncin-Lafitte, P. Wolf, "Gravitational redshift test with the future ACES mission", Class. Quantum Grav. 36, 245004 (2019), doi:10.1088/1361-6382/ab4f25, arXiv:1907.12320. It forecasts the 2–3 ppm target with an orbit requirement of about 300 m.
- F. Meynadier, P. Delva, C. le Poncin-Lafitte, C. Guerlin, P. Wolf, "Atomic clock ensemble in space (ACES) data analysis", Class. Quantum Grav. 35, 035018 (2018), doi:10.1088/1361-6382/aaa279, arXiv:1709.06491.
- L. Blanchet, C. Salomon, P. Teyssandier, P. Wolf, "Relativistic theory for time and frequency transfer to order c⁻³", A&A 370, 320–329 (2001), doi:10.1051/0004-6361:20010233, arXiv:gr-qc/0010108.
- L. Duchayne, F. Mercier, P. Wolf, "Orbit determination for next generation space clocks", A&A 504, 653–661 (2009), doi:10.1051/0004-6361/200809613, arXiv:0708.2387. It sets the ACES orbit requirement at about 10 m in position for the frequency comparison.

**Orbit requirement.** The redshift test of the ACES science team needs an orbit good to about 300 m (Savalle) or 10 m (Meynadier, Duchayne). The CLK viewer's orbit, at about 2.6 km at the arc end, is a display-grade orbit. It is not a redshift-test orbit, and the page must not present its sums as a test of the redshift.

## 9. Left for later steps
- **C2:** the ELT elevation masks, and the detector cone (1 rad or 120°).
- **C3:** the station coordinates and heights (Z-3).
- **C5:** numerical J2 checks of quantities A and C (`CLK-J2-PERIODIC-TOTAL-AMP`, `CLK-J2-RESID-AFTER-RV-AMP`), each against its own quantity; the virial identity on the engine's per-term outputs; the IERS mapping function in place of 1/sin E; and per-pass window-edge errors from each pass's Ė.

## References (all accessed 2026-12-27)
- **[IERS]** G. Petit, B. Luzum (eds.), *IERS Conventions (2010)*, IERS Technical Note 36, BKG, Frankfurt am Main, 2010. Used: ch. 1 (Table 1.1; 2017 update), ch. 9 (2013 update) and ch. 10.
- N. Ashby, "Relativity in the Global Positioning System", *Living Rev. Relativ.* 6, 1 (2003), doi:10.12942/lrr-2003-1.
- L. Blanchet, C. Salomon, P. Teyssandier, P. Wolf, A&A 370, 320 (2001) (above).
- E. Savalle et al., CQG 36, 245004 (2019); F. Meynadier et al., CQG 35, 035018 (2018); L. Duchayne et al., A&A 504, 653 (2009) (above).
- L. Cacciapuoti et al., "Atomic Clock Ensemble in Space", arXiv:2411.02912 (2024). No journal reference was found.
- K. U. Schreiber et al. 2009; A. Schlicht et al. 2011; U. Schreiber et al. 2013; I. Prochazka et al. 2010 and 2014 (above).
- D. A. Vallado, B. Bastida Virgili, T. Flohrer, "Improved SSA through orbit determination of two-line element sets", 6th European Conf. on Space Debris, ESA SP-723 (2013).
- C. Levit, W. Marshall, "Improved orbit predictions using two-line elements", *Adv. Space Res.* 47, 1107 (2011), doi:10.1016/j.asr.2010.10.017.
- T. Flohrer, H. Krag, H. Klinkrad, B. Bastida Virgili, C. Früh, "Improving ESA's collision risk estimates by an assessment of the TLE orbit errors of the US SSN catalogue", 5th European Conf. on Space Debris, ESA SP-672 (2009).
- D. A. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, "Revisiting Spacetrack Report #3", AIAA 2006-6753. Only the main text was read: "the accuracy of the propagator is generally in the kilometer-level range" (p. 4).
- J. Kouba, "Improved relativistic transformations in GPS", *GPS Solut.* 8, 170 (2004). Not read (paywalled); its J2 formula is known here through V. Formichella et al., *GPS Solut.* 25, 56 (2021).
- L. Sánchez et al., *J. Geod.* 90, 815 (2016); H. Moritz, *J. Geod.* 74, 128 (2000).
- NASA NSSDC Moon and Earth fact sheets (nssdc.gsfc.nasa.gov).
