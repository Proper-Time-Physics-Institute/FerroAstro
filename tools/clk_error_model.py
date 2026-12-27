# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Closed forms of the CLK error model (ADR-0023 step C1; CLK-001, CLK-002, CLK-008).

Every ``analytic`` row of ``tests/vectors/clk.toml`` is a closed form of the ``defined`` and
``measured`` input rows of the same file (and, for the GPS and Galileo cross-checks, of the
PHY-022 input rows of ``phy022-clocks.toml``). This script evaluates each closed form in 40-digit
arithmetic, independently of any FerroAstro code, and

* ``--check`` (default) fails if a committed value differs from its closed form by more than a
  tenth of the row's tolerance, or if a cross-check row disagrees with the PHY-022 row it
  reproduces by more than that row's tolerance;
* ``--write`` rewrites the ``value`` line of every analytic row from its closed form.

The closed forms and their sources are listed in ``docs/validation/clk-error-model.md``. They are
written from the IERS Conventions (2010) chapter 10, Ashby 2003 and Blanchet et al. 2001; no
source code was consulted. Rates are fractional (dimensionless), offsets are in the unit of their
row. Run ``uv run python clk_error_model.py``; ``tests/test_clk_error_model.py`` runs the same
check with negative controls.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from collections.abc import Callable, Mapping
from pathlib import Path
from typing import Any

import mpmath

ROOT = Path(__file__).resolve().parent.parent
VECTORS = ROOT / "tests" / "vectors"
CLK = VECTORS / "clk.toml"
DIGITS = 40
SIG = 12
"""Significant digits written by ``--write``."""
CHECK_FRACTION = mpmath.mpf("0.1")
"""A committed value may differ from its closed form by this fraction of its tolerance."""

mpmath.mp.dps = DIGITS
Mpf = Any  # mpmath ships no type information
Inputs = Mapping[str, Mpf]


def _f(x: object) -> Mpf:
    return mpmath.mpf(str(x))


def load_rows(paths: list[Path] | None = None) -> dict[str, dict[str, Any]]:
    """Every vector row of ``clk.toml`` and ``phy022-clocks.toml``, by id."""
    rows: dict[str, dict[str, Any]] = {}
    for path in paths or [CLK, VECTORS / "phy022-clocks.toml"]:
        for vec in tomllib.loads(path.read_text(encoding="utf-8")).get("vector", []):
            rows[str(vec["id"])] = vec
    return rows


def inputs(rows: Mapping[str, Mapping[str, Any]]) -> dict[str, Mpf]:
    """Return the non-analytic rows as 40-digit numbers (the inputs of every closed form)."""
    return {k: _f(v["value"]) for k, v in rows.items() if v.get("kind") != "analytic"}


# ---- geometry helpers ----------------------------------------------------------------------


def _x(i: Inputs, r: Mpf) -> Mpf:
    """GM/(r c^2), the monopole potential depth over c^2."""
    return i["CLK-IN-GM-E"] / (r * i["CLK-IN-C"] ** 2)


def _n(i: Inputs) -> Mpf:
    """Mean motion of the reference circular orbit."""
    return mpmath.sqrt(i["CLK-IN-GM-E"] / i["CLK-IN-ISS-R"] ** 3)


def _p2_mean(i: Inputs) -> Mpf:
    """Orbit mean of P2(sin phi) on a circular orbit of inclination i: (3/4) sin^2 i - 1/2."""
    s2 = mpmath.sin(mpmath.radians(i["CLK-IN-ISS-INC"])) ** 2
    return mpmath.mpf(3) / 4 * s2 - mpmath.mpf(1) / 2


def _j2_scale(i: Inputs) -> Mpf:
    """(GM/(r c^2)) J2 (a_E/r)^2 at the reference radius."""
    r = i["CLK-IN-ISS-R"]
    return _x(i, r) * i["CLK-IN-J2"] * (i["CLK-IN-AE"] / r) ** 2


def _ashby89(i: Inputs) -> Mpf:
    """Ashby 2003 eq. (89) amplitude sqrt(GM/a^3) J2 a_E^2 sin^2 i/(2c^2), in s."""
    s2 = mpmath.sin(mpmath.radians(i["CLK-IN-ISS-INC"])) ** 2
    return _n(i) * i["CLK-IN-J2"] * i["CLK-IN-AE"] ** 2 * s2 / (2 * i["CLK-IN-C"] ** 2)


def _per_day(i: Inputs, rate: Mpf, unit: Mpf) -> Mpf:
    return rate * i["CLK-IN-DAY"] / unit


US = mpmath.mpf("1e-6")
NS = mpmath.mpf("1e-9")
PS = mpmath.mpf("1e-12")


def _theta(i: Inputs, elev_deg: Mpf, r: Mpf | None = None) -> Mpf:
    """Geocentric angle between a station on a sphere of radius a_E and the ISS at elevation E."""
    r, re = (i["CLK-IN-ISS-R"] if r is None else r), i["CLK-IN-AE"]
    e = mpmath.radians(elev_deg)
    return mpmath.acos(re * mpmath.cos(e) / r) - e


def _rho(i: Inputs, elev_deg: Mpf, r: Mpf | None = None) -> Mpf:
    """Slant range from the station to the ISS at elevation E (spherical Earth, radius a_E)."""
    r, re = (i["CLK-IN-ISS-R"] if r is None else r), i["CLK-IN-AE"]
    e = mpmath.radians(elev_deg)
    return mpmath.sqrt(r**2 - (re * mpmath.cos(e)) ** 2) - re * mpmath.sin(e)


def _sagnac(i: Inputs, elev_deg: Mpf) -> Mpf:
    """Sagnac term omega . (x_g x x_s)/c^2, both points in the equatorial plane (its maximum)."""
    th = _theta(i, elev_deg)
    return (
        i["CLK-IN-OMEGA-E"]
        * i["CLK-IN-AE"]
        * i["CLK-IN-ISS-R"]
        * mpmath.sin(th)
        / i["CLK-IN-C"] ** 2
    )


def _shapiro(i: Inputs, elev_deg: Mpf, r: Mpf | None = None) -> Mpf:
    """(2GM/c^3) ln[(r_g + r_s + rho)/(r_g + r_s - rho)]."""
    r = i["CLK-IN-ISS-R"] if r is None else r
    s = i["CLK-IN-AE"] + r
    rho = _rho(i, elev_deg, r)
    return 2 * i["CLK-IN-GM-E"] / i["CLK-IN-C"] ** 3 * mpmath.log((s + rho) / (s - rho))


def _elev_rate(i: Inputs, elev_deg: Mpf, culm_deg: Mpf | None = None) -> Mpf:
    """|dE/dt| at elevation E of a pass culminating at ``culm_deg`` (90 deg: overhead).

    The sub-satellite point moves along a great circle at the angular rate n - omega (an
    equatorial pass). The station is a cross-track angle beta = theta(E_culm) from it, so the
    geocentric angle obeys cos theta = cos beta cos alpha with alpha = (n - omega) t, and
    d theta/dt = (n - omega) sin alpha cos beta / sin theta. The overhead pass (beta = 0) gives
    the largest rate at a given E; lower culminations give smaller rates.
    """
    r, re = i["CLK-IN-ISS-R"], i["CLK-IN-AE"]
    culm = mpmath.mpf(90) if culm_deg is None else culm_deg

    def elev(th: Mpf) -> Mpf:
        return mpmath.atan2(r * mpmath.cos(th) - re, r * mpmath.sin(th))

    th = _theta(i, elev_deg)
    beta = _theta(i, culm)
    cos_alpha = mpmath.cos(th) / mpmath.cos(beta)
    sin_alpha = mpmath.sqrt(1 - cos_alpha**2)
    dth = (_n(i) - i["CLK-IN-OMEGA-E"]) * sin_alpha * mpmath.cos(beta) / mpmath.sin(th)
    return abs(mpmath.diff(elev, th)) * dth


def _drag_ds(i: Inputs, decay_id: str) -> Mpf:
    """Along-track lead (3/4) n adot T^2 of a decaying orbit over the arc T (one day)."""
    adot = i[decay_id] / i["CLK-IN-DAY"]
    return mpmath.mpf(3) / 4 * _n(i) * adot * i["CLK-IN-DAY"] ** 2


def _n_orbits(i: Inputs) -> Mpf:
    return i["CLK-IN-DAY"] * _n(i) / (2 * mpmath.pi)


def _sgp4_drift(i: Inputs) -> Mpf:
    """Along-track drift of SGP4 over the one-day arc, in m: the growth rate (m/day) times 1 day."""
    return i["CLK-SGP4-GROWTH"]


def _fit_da(i: Inputs) -> Mpf:
    """Fitted semi-major-axis error dL/(3 pi N)."""
    return _sgp4_drift(i) / (3 * mpmath.pi * _n_orbits(i))


def _eps_end(i: Inputs, decay_id: str) -> Mpf:
    """Position error at the arc end: SGP4 epoch error plus one day of growth, with drag."""
    eps_s = i["CLK-SGP4-EPOCH-ERR"] + _sgp4_drift(i)
    eps_f = _drag_ds(i, decay_id) / 6
    return mpmath.sqrt(eps_s**2 + eps_f**2)


def _edge_along(i: Inputs, decay_id: str) -> Mpf:
    """Along-track part ds/v of the window-edge error at the arc end, in s."""
    return _eps_end(i, decay_id) / mpmath.sqrt(i["CLK-IN-GM-E"] / i["CLK-IN-ISS-R"])


def _edge_radial(i: Inputs, decay_id: str) -> Mpf:
    """Radial part dh/rho at the low elevation, in rad; divided by E-dot it is a time."""
    dh = _eps_end(i, decay_id) * _radial_fraction(i)
    return dh / _rho(i, i["CLK-IN-ELEV-LOW"])


def _window_edge(i: Inputs, decay_id: str, culm_deg: Mpf | None = None) -> Mpf:
    """Edge-time error sqrt((ds/v)^2 + (dh/(rho Edot))^2) at the low elevation, arc end."""
    edot = _elev_rate(i, i["CLK-IN-ELEV-LOW"], culm_deg)
    return mpmath.sqrt(_edge_along(i, decay_id) ** 2 + (_edge_radial(i, decay_id) / edot) ** 2)


def _culm_for_edge(i: Inputs, decay_id: str, edge_s: Mpf) -> Mpf:
    """Lowest culmination elevation (deg) whose window-edge error is at most ``edge_s``."""
    lo, hi = i["CLK-IN-ELEV-LOW"] + mpmath.mpf("1e-6"), mpmath.mpf(90)
    for _ in range(200):
        mid = (lo + hi) / 2
        if _window_edge(i, decay_id, mid) > edge_s:
            lo = mid
        else:
            hi = mid
    return hi


def _periodic_amp(i: Inputs, decay_id: str) -> Mpf:
    """Clock amplitude of a periodic orbit error at the orbital period, in s.

    A velocity error dv = n ds gives a rate v dv/c^2; a radial error dr at fixed energy gives
    2 GM dr/(r^2 c^2). Integrated over a period, each rate becomes rate/n; the two add linearly.
    """
    r = i["CLK-IN-ISS-R"]
    ds = _eps_end(i, decay_id)
    dr = ds * _radial_fraction(i)
    v = mpmath.sqrt(i["CLK-IN-GM-E"] / r)
    return (v * ds + 2 * i["CLK-IN-GM-E"] * dr / (r**2 * _n(i))) / i["CLK-IN-C"] ** 2


def _radial_fraction(i: Inputs) -> Mpf:
    """Radial over along-track TLE error: the ratio of the cited LEO sigmas."""
    return i["CLK-SGP4-SIGMA-RADIAL"] / i["CLK-SGP4-SIGMA-ALONG"]


def _tropo_zenith(i: Inputs) -> Mpf:
    """Mendes-Pavlis zenith hydrostatic delay (IERS 2010 eqs. 9.3-9.5), in s.

    Evaluated at the standard pressure, latitude 45 deg (cos 2 phi = 0) and height 0 (f_s = 1).
    """
    s2 = 1 / i["CLK-IN-LAMBDA-ELT"] ** 2
    k0, k1, k2, k3 = (i[f"CLK-IN-MP-K{j}"] for j in range(4))
    fh = (
        mpmath.mpf("1e-2")
        * (k1 * (k0 + s2) / (k0 - s2) ** 2 + k3 * (k2 + s2) / (k2 - s2) ** 2)
        * i["CLK-IN-MP-CCO2"]
    )
    return i["CLK-IN-MP-COEFF"] * fh * i["CLK-IN-P-STD"] / i["CLK-IN-C"]


def _tropo_asym(i: Inputs) -> Mpf:
    """Half the change of a 1/sin E slant delay between the two legs (2 rho/c apart), in s."""
    e = mpmath.radians(i["CLK-IN-ELEV-LOW"])
    edot = _elev_rate(i, i["CLK-IN-ELEV-LOW"])
    rate = _tropo_zenith(i) * mpmath.cos(e) / mpmath.sin(e) ** 2 * edot
    return rate * _rho(i, i["CLK-IN-ELEV-LOW"]) / i["CLK-IN-C"]


def _shapiro_net_bound(i: Inputs) -> Mpf:
    """Half the change of the Shapiro term between the legs: |dS/drho| v (2 rho/c) / 2, in s."""
    s = i["CLK-IN-AE"] + i["CLK-IN-ISS-R"]
    rho = _rho(i, i["CLK-IN-ELEV-LOW"])
    ds = 2 * i["CLK-IN-GM-E"] / i["CLK-IN-C"] ** 3 * 2 * s / (s**2 - rho**2)
    v = mpmath.sqrt(i["CLK-IN-GM-E"] / i["CLK-IN-ISS-R"])
    return ds * v * rho / i["CLK-IN-C"]


def _gps_first_order(i: Inputs, rotating: bool) -> Mpf:
    """PHY-022 (a) with the CLK-001 first-order rates, in us/day (km inputs of phy022)."""
    gm = i["PHY022-GM-EARTH"] * mpmath.mpf(10) ** 9
    a = i["PHY022-A-GPS"] * 1000
    rg = i["PHY022-R-GROUND"] * 1000
    c2 = i["CLK-IN-C"] ** 2
    vg2 = (i["PHY022-OMEGA-EARTH"] * rg) ** 2 if rotating else mpmath.mpf(0)
    sat = -(gm / a + gm / (2 * a)) / c2
    ground = -(gm / rg + vg2 / 2) / c2
    return _per_day(i, sat - ground, US)


def _ecc_amp(gm: Mpf, a: Mpf, e: Mpf, c: Mpf) -> Mpf:
    """Amplitude (2/c^2) sqrt(GM a) e of the eccentricity term, in s."""
    return 2 * mpmath.sqrt(gm * a) * e / c**2


def _tidal_sum(i: Inputs, r: Mpf) -> Mpf:
    """Sum over the Moon and the Sun of GM_b r^2/d_b^3 at their least distances, in m^2/s^2."""
    gm_moon = i["CLK-IN-GM-E"] * i["CLK-IN-MOON-EARTH-RATIO"]
    moon = gm_moon * r**2 / i["CLK-IN-D-MOON-MIN"] ** 3
    return moon + i["CLK-IN-GM-SUN"] * r**2 / i["CLK-IN-D-SUN-MIN"] ** 3


def _tidal_ground_semidiurnal(i: Inputs) -> Mpf:
    """Bound on the ground clock's semidiurnal tidal offset amplitude, in s.

    The semidiurnal part of P2(cos psi) at the ground has amplitude at most 3/4; the rate
    amplitude (3/4) sum GM_b R^2/d_b^3 / c^2 integrates at the M2 frequency, the lower of the
    two bodies' semidiurnal frequencies, to rate/omega_M2.
    """
    omega_m2 = 2 * mpmath.pi / (i["CLK-IN-PERIOD-M2"] * i["CLK-IN-DAY"])
    rate = mpmath.mpf(3) / 4 * _tidal_sum(i, i["CLK-IN-AE"]) / i["CLK-IN-C"] ** 2
    return rate / omega_m2


def _tidal_iss_mean(i: Inputs) -> Mpf:
    """Bound the ISS's orbit-mean tidal potential over c^2, using |<P2>| <= 1/2."""
    return _tidal_sum(i, i["CLK-IN-ISS-R"]) / 2 / i["CLK-IN-C"] ** 2


def _tidal_bound(i: Inputs) -> Mpf:
    """Bound |U_tidal(ISS) - U_tidal(ground)|/c^2 for the Sun and the Moon.

    Sum over both bodies of GM_b (r_s^2 + r_g^2/2) / d_b^3 / c^2 (P2 between -1/2 and 1).
    """
    gm_moon = i["CLK-IN-GM-E"] * i["CLK-IN-MOON-EARTH-RATIO"]
    rs, rg = i["CLK-IN-ISS-R"], i["CLK-IN-AE"]
    total = mpmath.mpf(0)
    for gm, d in ((gm_moon, i["CLK-IN-D-MOON-MIN"]), (i["CLK-IN-GM-SUN"], i["CLK-IN-D-SUN-MIN"])):
        total += gm * (rs**2 + rg**2 / 2) / d**3
    return total / i["CLK-IN-C"] ** 2


# ---- the analytic rows ---------------------------------------------------------------------

Form = Callable[[Inputs], Mpf]

FORMS: dict[str, Form] = {
    # Circular-orbit closed forms at the reference ISS orbit (CLK-001).
    "CLK-ISS-VEL-RATE": lambda i: -_x(i, i["CLK-IN-ISS-R"]) / 2,
    "CLK-ISS-VEL-DAY": lambda i: _per_day(i, -_x(i, i["CLK-IN-ISS-R"]) / 2, US),
    "CLK-ISS-POT-GEOID-RATE": lambda i: i["CLK-IN-LG"] - _x(i, i["CLK-IN-ISS-R"]),
    "CLK-ISS-POT-GEOID-DAY": lambda i: _per_day(i, i["CLK-IN-LG"] - _x(i, i["CLK-IN-ISS-R"]), US),
    "CLK-ISS-NET-TT-RATE": lambda i: i["CLK-IN-LG"] - 3 * _x(i, i["CLK-IN-ISS-R"]) / 2,
    "CLK-ISS-NET-TT-DAY": lambda i: _per_day(
        i, i["CLK-IN-LG"] - 3 * _x(i, i["CLK-IN-ISS-R"]) / 2, US
    ),
    "CLK-ISS-TCG-RATE": lambda i: -3 * _x(i, i["CLK-IN-ISS-R"]) / 2,
    "CLK-ISS-C4-NEGLECTED": lambda i: mpmath.mpf(9) / 8 * _x(i, i["CLK-IN-ISS-R"]) ** 2,
    "CLK-W0-LG-DIFF-RATE": lambda i: (
        (i["CLK-IN-W0-IAU2000"] - i["CLK-IN-W0-IAG2015"]) / i["CLK-IN-C"] ** 2
    ),
    "CLK-LG-FROM-W0": lambda i: i["CLK-IN-W0-IAU2000"] / i["CLK-IN-C"] ** 2,
    # J2 (CLK-001, CLK-002).
    "CLK-J2-P2-MEAN": _p2_mean,
    "CLK-J2-POT-SECULAR-RATE": lambda i: _j2_scale(i) * _p2_mean(i),
    "CLK-J2-SPEED-SECULAR-RATE": lambda i: 3 * _j2_scale(i) * _p2_mean(i) / 2,
    "CLK-J2-TOTAL-SECULAR-RATE": lambda i: 5 * _j2_scale(i) * _p2_mean(i) / 2,
    "CLK-J2-TOTAL-SECULAR-DAY": lambda i: _per_day(i, 5 * _j2_scale(i) * _p2_mean(i) / 2, NS),
    "CLK-J2-POT-PERIODIC-RATE-AMP": lambda i: (
        _j2_scale(i) * 3 * mpmath.sin(mpmath.radians(i["CLK-IN-ISS-INC"])) ** 2 / 4
    ),
    "CLK-J2-POT-PERIODIC-AMP": lambda i: (
        _j2_scale(i)
        * 3
        * mpmath.sin(mpmath.radians(i["CLK-IN-ISS-INC"])) ** 2
        / 4
        / (2 * _n(i))
        / NS
    ),
    "CLK-J2-PERIODIC-TOTAL-AMP": lambda i: _ashby89(i) / NS,
    "CLK-J2-RV-TERM-AMP": lambda i: 2 * _ashby89(i) / NS,
    "CLK-J2-RESID-AFTER-RV-AMP": lambda i: 3 * _ashby89(i) / NS,
    "CLK-J2-SECULAR-ASHBY85-RATE": lambda i: (
        -mpmath.mpf(7)
        / 2
        * _j2_scale(i)
        * (1 - 3 * mpmath.sin(mpmath.radians(i["CLK-IN-ISS-INC"])) ** 2 / 2)
    ),
    # Eccentricity term (CLK-001), and its PHY-022 and GPS cross-checks.
    "CLK-ISS-ECC-AMP": lambda i: (
        _ecc_amp(i["CLK-IN-GM-E"], i["CLK-IN-ISS-R"], i["CLK-IN-ISS-ECC"], i["CLK-IN-C"]) / NS
    ),
    "CLK-GALILEO56-ECC-AMP": lambda i: (
        _ecc_amp(
            i["PHY022-GM-EARTH"] * mpmath.mpf(10) ** 9,
            i["PHY022-A-GALILEO56"] * 1000,
            i["PHY022-E-GALILEO56"],
            i["CLK-IN-C"],
        )
        / NS
    ),
    "CLK-GPS-ECC-COEFF": lambda i: 2 * mpmath.sqrt(i["CLK-IN-GM-E"]) / i["CLK-IN-C"] ** 2,
    "CLK-GPS-RATE-VS-TT": lambda i: i["CLK-IN-LG"] - 3 * _x(i, i["PHY022-A-GPS"] * 1000) / 2,
    "CLK-GPS-ROT-FIRST-ORDER": lambda i: _gps_first_order(i, rotating=True),
    "CLK-GPS-REST-FIRST-ORDER": lambda i: _gps_first_order(i, rotating=False),
    # Station height and tides (CLK-001).
    "CLK-HEIGHT-RATE-PER-KM": lambda i: (
        (i["CLK-IN-GAMMA-EQ"] + i["CLK-IN-GAMMA-POLE"]) / 2 * 1000 / i["CLK-IN-C"] ** 2
    ),
    "CLK-HEIGHT-DAY-PER-KM": lambda i: _per_day(
        i, (i["CLK-IN-GAMMA-EQ"] + i["CLK-IN-GAMMA-POLE"]) / 2 * 1000 / i["CLK-IN-C"] ** 2, NS
    ),
    "CLK-TIDAL-RATE-BOUND": _tidal_bound,
    "CLK-TIDAL-GROUND-SEMIDIURNAL-AMP": lambda i: _tidal_ground_semidiurnal(i) / PS,
    "CLK-TIDAL-ISS-MEAN-RATE-BOUND": _tidal_iss_mean,
    "CLK-TIDAL-ISS-MEAN-DAY-BOUND": lambda i: _per_day(i, _tidal_iss_mean(i), PS),
    # Link terms on synthetic geometry (CLK-002).
    "CLK-LINK-RHO-ZENITH": lambda i: _rho(i, mpmath.mpf(90)) / 1000,
    "CLK-LINK-RHO-LOW": lambda i: _rho(i, i["CLK-IN-ELEV-LOW"]) / 1000,
    "CLK-LINK-LT-ZENITH": lambda i: _rho(i, mpmath.mpf(90)) / i["CLK-IN-C"] / mpmath.mpf("1e-3"),
    "CLK-LINK-LT-LOW": lambda i: _rho(i, i["CLK-IN-ELEV-LOW"]) / i["CLK-IN-C"] / mpmath.mpf("1e-3"),
    "CLK-LINK-SAGNAC-LOW": lambda i: _sagnac(i, i["CLK-IN-ELEV-LOW"]) / NS,
    "CLK-LINK-SAGNAC-HORIZON": lambda i: _sagnac(i, mpmath.mpf(0)) / NS,
    "CLK-LINK-SHAPIRO-ZENITH": lambda i: _shapiro(i, mpmath.mpf(90)) / PS,
    "CLK-LINK-SHAPIRO-LOW": lambda i: _shapiro(i, i["CLK-IN-ELEV-LOW"]) / PS,
    "CLK-LINK-SHAPIRO-HORIZON": lambda i: _shapiro(i, mpmath.mpf(0)) / PS,
    "CLK-LINK-SHAPIRO-NET-BOUND": lambda i: _shapiro_net_bound(i) / PS,
    "CLK-LINK-SAT-MOTION-GROSS": lambda i: (
        _rho(i, i["CLK-IN-ELEV-LOW"])
        * mpmath.sqrt(i["CLK-IN-GM-E"] / i["CLK-IN-ISS-R"])
        / i["CLK-IN-C"] ** 2
        / NS
    ),
    "CLK-LINK-SAT-MOTION-NET": lambda i: mpmath.mpf(0),
    "CLK-LINK-TROPO-ZENITH": lambda i: _tropo_zenith(i) / NS,
    "CLK-LINK-TROPO-ASYM-LOW": lambda i: _tropo_asym(i) / PS,
    "CLK-FIT-RADIAL-FRACTION": _radial_fraction,
    "CLK-LINK-ELEV-RATE-CULMMIN": lambda i: _elev_rate(
        i, i["CLK-IN-ELEV-LOW"], i["CLK-IN-CULM-MIN"]
    ),
    "CLK-LINK-ELEV-RATE-LOW": lambda i: _elev_rate(i, i["CLK-IN-ELEV-LOW"]),
    # Closed forms at the literature's own altitudes (for the published-value rows).
    "CLK-ISS-POT-GEOID-RATE-AT-BLANCHET": lambda i: (
        i["CLK-IN-LG"] - _x(i, i["CLK-IN-AE"] + i["CLK-IN-H-BLANCHET"])
    ),
    "CLK-ISS-VEL-RATE-AT-SAVALLE": lambda i: -_x(i, i["CLK-IN-AE"] + i["CLK-IN-H-SAVALLE"]) / 2,
    "CLK-LINK-SHAPIRO-ZENITH-AT-BLANCHET": lambda i: (
        _shapiro(i, mpmath.mpf(90), i["CLK-IN-AE"] + i["CLK-IN-H-BLANCHET"]) / PS
    ),
    "CLK-LINK-SHAPIRO-HORIZON-AT-BLANCHET": lambda i: (
        _shapiro(i, mpmath.mpf(0), i["CLK-IN-AE"] + i["CLK-IN-H-BLANCHET"]) / PS
    ),
    # Sensitivities of the rate terms to orbit errors (CLK-002 accuracy statement).
    "CLK-SENS-RADIAL-POT": lambda i: _x(i, i["CLK-IN-ISS-R"]) / i["CLK-IN-ISS-R"] * 1000,
    "CLK-SENS-RADIAL-FIXED-ENERGY": lambda i: (
        2 * _x(i, i["CLK-IN-ISS-R"]) / i["CLK-IN-ISS-R"] * 1000
    ),
    "CLK-SENS-SMA": lambda i: 3 * _x(i, i["CLK-IN-ISS-R"]) / (2 * i["CLK-IN-ISS-R"]) * 1000,
    "CLK-SENS-VEL": lambda i: (
        mpmath.sqrt(i["CLK-IN-GM-E"] / i["CLK-IN-ISS-R"]) / i["CLK-IN-C"] ** 2
    ),
    # Fit error budget (CLK-008).
    "CLK-FIT-N-ORBITS": _n_orbits,
    "CLK-FIT-DA": _fit_da,
    "CLK-FIT-SECULAR-RATE-ERR": lambda i: (
        3 * _x(i, i["CLK-IN-ISS-R"]) / (2 * i["CLK-IN-ISS-R"]) * _fit_da(i)
    ),
    "CLK-FIT-RESID-END-FACTOR": lambda i: mpmath.mpf(1) / 6,
    "CLK-FIT-RESID-RMS-FACTOR": lambda i: 1 / (6 * mpmath.sqrt(5)),
    "CLK-FIT-DRAG-DS-TYPICAL": lambda i: _drag_ds(i, "CLK-IN-DECAY-TYPICAL") / 1000,
    "CLK-FIT-DRAG-DS-HIGH": lambda i: _drag_ds(i, "CLK-IN-DECAY-HIGH") / 1000,
    "CLK-FIT-DRAG-END-TYPICAL": lambda i: _drag_ds(i, "CLK-IN-DECAY-TYPICAL") / 6000,
    "CLK-FIT-DRAG-END-HIGH": lambda i: _drag_ds(i, "CLK-IN-DECAY-HIGH") / 6000,
    "CLK-FIT-EPS-END-TYPICAL": lambda i: _eps_end(i, "CLK-IN-DECAY-TYPICAL") / 1000,
    "CLK-FIT-EPS-END-HIGH": lambda i: _eps_end(i, "CLK-IN-DECAY-HIGH") / 1000,
    "CLK-WINDOW-EDGE-ALONG-TYPICAL": lambda i: _edge_along(i, "CLK-IN-DECAY-TYPICAL"),
    "CLK-WINDOW-EDGE-RADIAL-TYPICAL": lambda i: _edge_radial(i, "CLK-IN-DECAY-TYPICAL"),
    "CLK-WINDOW-EDGE-ALONG-HIGH": lambda i: _edge_along(i, "CLK-IN-DECAY-HIGH"),
    "CLK-WINDOW-EDGE-RADIAL-HIGH": lambda i: _edge_radial(i, "CLK-IN-DECAY-HIGH"),
    "CLK-WINDOW-EDGE-TYPICAL": lambda i: _window_edge(i, "CLK-IN-DECAY-TYPICAL"),
    "CLK-WINDOW-EDGE-TYPICAL-CULMMIN": lambda i: _window_edge(
        i, "CLK-IN-DECAY-TYPICAL", i["CLK-IN-CULM-MIN"]
    ),
    "CLK-WINDOW-EDGE-HIGH-CULMMIN": lambda i: _window_edge(
        i, "CLK-IN-DECAY-HIGH", i["CLK-IN-CULM-MIN"]
    ),
    "CLK-WINDOW-CULM-HALF-SECOND-TYPICAL": lambda i: _culm_for_edge(
        i, "CLK-IN-DECAY-TYPICAL", mpmath.mpf("0.5")
    ),
    "CLK-WINDOW-EDGE-HIGH": lambda i: _window_edge(i, "CLK-IN-DECAY-HIGH"),
    "CLK-ACC-PERIODIC-AMP": lambda i: _periodic_amp(i, "CLK-IN-DECAY-TYPICAL") / NS,
}

CROSS_CHECKS: dict[str, str] = {
    "CLK-GPS-ROT-FIRST-ORDER": "PHY022-GPS-ROT-S",
    "CLK-GPS-REST-FIRST-ORDER": "PHY022-GPS-REST-S",
    "CLK-GALILEO56-ECC-AMP": "PHY022-GALILEO56-PERIODIC-S",
}
"""Closed form -> the PHY-022 row it must reproduce within that row's tolerance."""

LITERATURE: dict[str, str] = {
    "CLK-LIT-BLANCHET-EINSTEIN": "CLK-ISS-POT-GEOID-RATE-AT-BLANCHET",
    "CLK-LIT-SAVALLE-DOPPLER": "CLK-ISS-VEL-RATE-AT-SAVALLE",
    "CLK-LIT-BLANCHET-SHAPIRO-ZENITH": "CLK-LINK-SHAPIRO-ZENITH-AT-BLANCHET",
    "CLK-LIT-BLANCHET-SHAPIRO-HORIZON": "CLK-LINK-SHAPIRO-HORIZON-AT-BLANCHET",
    "CLK-LIT-ASHBY-ECC-COEFF": "CLK-GPS-ECC-COEFF",
    "CLK-LIT-ASHBY-GPS-RATE": "CLK-GPS-RATE-VS-TT",
}
"""Published value -> the closed form, at the paper's own inputs, that must fall inside it.

These are the only analytic rows of clk.toml that are not closed forms of the file. They are
quoted from papers (ADR-0004 has no published-value kind; see the clk.toml header) and are
selected by this registry, not by their id.
"""


def tolerance(row: Mapping[str, Any]) -> Mpf:
    """``max(abs, rel |value|)``, the pass band of ``ferroastro-vectors``."""
    tol = row.get("tolerance") or {}
    return max(_f(tol.get("abs", 0)), _f(tol.get("rel", 0)) * abs(_f(row["value"])))


def check(rows: Mapping[str, Mapping[str, Any]]) -> list[str]:
    """Every discrepancy between the committed rows and their closed forms."""
    i = inputs(rows)
    problems: list[str] = []
    analytic = {
        k
        for k, v in rows.items()
        if v.get("kind") == "analytic" and k.startswith("CLK-") and k not in LITERATURE
    }
    for vid in sorted(analytic - set(FORMS)):
        problems.append(f"{vid}: analytic row without a closed form here")
    for vid in sorted(set(FORMS) - analytic):
        problems.append(f"{vid}: closed form without an analytic row in clk.toml")
    for vid in sorted(set(FORMS) & analytic):
        got = FORMS[vid](i)
        diff = abs(got - _f(rows[vid]["value"]))
        if diff > CHECK_FRACTION * tolerance(rows[vid]):
            problems.append(f"{vid}: committed {rows[vid]['value']}, closed form {nstr(got)}")
    for lit, form in sorted(LITERATURE.items()):
        if lit not in rows:
            problems.append(f"{lit}: published row missing from clk.toml")
            continue
        diff = abs(FORMS[form](i) - _f(rows[lit]["value"]))
        if diff > tolerance(rows[lit]):
            problems.append(f"{form}: {nstr(FORMS[form](i))} misses {lit} by {nstr(diff)}")
    for vid, ref in CROSS_CHECKS.items():
        if vid in rows and ref in rows:
            diff = abs(FORMS[vid](i) - _f(rows[ref]["value"]))
            if diff > tolerance(rows[ref]):
                problems.append(f"{vid}: {nstr(FORMS[vid](i))} misses {ref} by {nstr(diff)}")
    return problems


def nstr(x: Mpf) -> str:
    """Format ``x`` as a TOML float with ``SIG`` significant digits."""
    text = str(mpmath.nstr(x, SIG, min_fixed=-4, max_fixed=6, strip_zeros=False))
    return text if any(ch in text for ch in ".e") else text + ".0"


def write(path: Path = CLK) -> int:
    """Rewrite the ``value`` line of each analytic row of ``path`` from its closed form."""
    rows = load_rows([path, VECTORS / "phy022-clocks.toml"])
    i = inputs(rows)
    blocks = re.split(r"(?m)^(?=\[\[vector\]\])", path.read_text(encoding="utf-8"))
    out = []
    for block in blocks:
        m = re.search(r'(?m)^id = "([A-Z0-9-]+)"$', block)
        if m and m.group(1) in FORMS and rows[m.group(1)].get("kind") == "analytic":
            new = nstr(FORMS[m.group(1)](i))
            out.append(re.sub(r"(?m)^value = .*$", f"value = {new}", block, count=1))
        else:
            out.append(block)
    path.write_text("".join(out), encoding="utf-8")
    return 0


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0] if __doc__ else None)
    ap.add_argument("--write", action="store_true", help="rewrite the analytic values")
    ap.add_argument("--check", action="store_true", help="check only (the default)")
    args = ap.parse_args(argv)
    if args.write:
        write()
    problems = check(load_rows())
    for p in problems:
        print(p)
    print(f"clk.toml: {len(FORMS)} closed forms, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
