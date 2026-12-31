// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! Near-Earth SGP4: initialisation and propagation, Hoots and Roehrich (1980), Section 6
//! (pp. 10–15). Equation labels `S-n` are those of the transcribed specification (ADR-0023,
//! amendment of 2026-12-30); STR#3 does not number its equations.
//!
//! Internal units (STR#3 p. 3, p. 77): Earth radii, minutes, radians.
//!
//! The equations are written as printed, with plain multiplications and additions: `mul_add`
//! would fuse roundings differently on different targets and hide the printed form.
#![allow(
    clippy::suboptimal_flops,
    reason = "equations kept in their printed form; no FMA contraction (reproducible rounding)"
)]

use crate::constants::{A30, AE, K2, K4, MINUTES_PER_DAY, XKE, XKMPER_KM, qoms2t_er4, s_er};
use crate::error::Sgp4Error;
use crate::tle::Tle;
use core::f64::consts::TAU;

/// Kepler iteration tolerance on `|Δ(E+ω)|`, radians (founder decision 2026-12-30, "AIAA values,
/// documented (Recommended)"): the 10⁻¹² of Spacetrack Report No. 6 that Vallado et al. (2006,
/// p. 7) call "commensurate with double-precision work".
pub const KEPLER_TOLERANCE: f64 = 1e-12;
/// Kepler iteration cap. FerroAstro choice: Vallado et al. (2006, p. 17) report at most 5
/// iterations at e = 0.9 for the corrected solver; 10 (the 1980 cap, p. 7) leaves margin.
pub const KEPLER_MAX_ITERATIONS: u32 = 10;
/// Bound on every Newton correction of the Kepler iteration, radians. FerroAstro choice within
/// the "0.9 – 1.0 for the maximum correction" of Vallado et al. (2006, p. 17). It also equals the
/// value commonly cited for the reference SGP4 code (reading note §9.1).
pub const KEPLER_MAX_STEP: f64 = 0.95;
/// Smallest value of `1 + cos i₀` used in the long-period term `𝕃_L` (S-35b): `√ε / 2 = 2⁻²⁷`
/// (≈ 7.45 × 10⁻⁹), with `ε` = [`f64::EPSILON`] = 2⁻⁵². FerroAstro choice, derived below:
/// Vallado et al. (2006, p. 15) set "a tolerance" near 180° inclination without a value, and no
/// source read for this crate gives one.
///
/// **What it protects.** Of the equations S-1 to S-39, only S-35b divides by `1 + θ`
/// (`θ = cos i₀`, an epoch value): `𝕃_L = A₃,₀ sin i₀ / (8 k₂ a β²) · e cos ω · (3 + 5θ)/(1 + θ)`.
/// No initialisation equation and no other propagation equation divides by `1 + θ` or by
/// `sin i₀`. The guard replaces the denominator by `max(1 + θ, guard)`.
///
/// **Criterion.** The computed denominator, and with it the quotient `(3 + 5θ)/(1 + θ)`, must
/// keep a relative rounding error of at most `√ε` (at least half of the 53 significand bits
/// correct); below that it is clamped. Every term stays finite either way.
///
/// **Derivation.** For `θ ∈ [−1, −½]` adjacent `f64` values are `ε/2` apart. `1 + θ` is then formed
/// exactly (Sterbenz), so its only error is that of `θ`: below one spacing, `ε/2`, for a
/// faithfully rounded `cos`. Rounding `i₀` to `f64` adds at most `ε · sin i₀`, below `ε · 2⁻¹³`
/// inside the clamped band, so negligible. The numerator `3 + 5θ ≈ −2` is accurate to a few `ε`.
/// The relative error of the quotient is therefore `(ε/2)/(1 + θ)`, and `(ε/2)/(1 + θ) ≤ √ε`
/// gives `1 + θ ≥ √ε/2 = 2⁻²⁷`. At the guard `|(3 + 5θ)/(1 + θ)| ≤ 2 · 2²⁷ = 2²⁸`, so `𝕃_L` is
/// bounded by `|A₃,₀ e / (8 k₂ a β²)| · sin i₀ · 2²⁸`, finite for every `e < 1`, `a > 0`.
///
/// **Behaviour.** `1 + cos δ ≈ δ²/2` with `δ = 180° − i₀`, so the clamp binds for
/// `δ < 2⁻¹³ rad` (≈ 0.006 994°): TLE inclinations from 179.9931° to 180.0000°. The clamp is
/// continuous in `i₀`, and inside the band `𝕃_L` falls to zero with `sin i₀` instead of growing
/// like `(1 + θ)^(−½)`. The four in-scope cases have `i₀` ≤ 98°, so it never binds for them.
///
/// **Provenance.** The first value, 1.5 × 10⁻¹², was chosen from the coder's prior general
/// knowledge and equals the value commonly cited for the widely used reference SGP4 code. It was
/// replaced by this derived value on founder decision 2026-12-30 ("Replace with a derived value
/// (Recommended)"); see reading note §9.1.
pub const INCLINATION_180_GUARD: f64 = 7.450_580_596_923_828e-9;
/// Near-Earth/deep-space boundary on the period from the recovered mean motion, minutes
/// (STR#3 p. 1; sgp4-spec §14.3).
pub const DEEP_SPACE_PERIOD_MIN: f64 = 225.0;

/// TEME position and velocity (Vallado et al. 2006, p. 5: "true equator, mean equinox"; of date
/// in the Appendix E mode).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemeState {
    /// Position in TEME, km.
    pub position_km: [f64; 3],
    /// Velocity in TEME, km/s.
    pub velocity_km_s: [f64; 3],
}

/// A near-Earth SGP4 propagator initialised from one TLE.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sgp4 {
    tle: Tle,
    // epoch mean elements, radians and rad/min
    i0: f64,
    node0: f64,
    omega0: f64,
    m0: f64,
    e0: f64,
    bstar: f64,
    // recovered mean motion and semi-major axis (S-5, S-6)
    n0dd: f64,
    a0dd: f64,
    // S-10 to S-21
    theta: f64,
    sin_i0: f64,
    xi: f64,
    eta: f64,
    qoms: f64,
    c1: f64,
    c3: f64,
    c4: f64,
    c5: f64,
    d2: f64,
    d3: f64,
    d4: f64,
    // secular rates (brackets of S-22 to S-24 times n''₀)
    mdot: f64,
    omegadot: f64,
    nodedot: f64,
    // S-29 coefficient
    node_drag_coef: f64,
    perigee_height_km: f64,
    simplified: bool,
}

/// The denominator `1 + θ` of S-35b, clamped from below at [`INCLINATION_180_GUARD`].
fn guarded_one_plus_theta(theta: f64) -> f64 {
    (1.0 + theta).max(INCLINATION_180_GUARD)
}

fn domain(
    quantity: &'static str,
    value: f64,
    unit: &'static str,
    valid: &'static str,
) -> Sgp4Error {
    Sgp4Error::ElementDomain {
        quantity,
        value,
        unit,
        valid,
    }
}

impl Sgp4 {
    /// Initialise from a TLE (S-0a, S-1 to S-21 and the branch test).
    ///
    /// # Errors
    /// [`Sgp4Error::ElementDomain`] for elements outside the equations' domain,
    /// [`Sgp4Error::DeepSpaceUnsupported`] on the deep-space branch, [`Sgp4Error::Unsettled`]
    /// where an initialisation constant is undefined and the Appendix E mode's guard is not
    /// settled by the sources (`e₀ = 0`, `η ≥ 1`).
    #[allow(
        clippy::too_many_lines,
        reason = "one equation block, S-0a to S-21, in print order"
    )]
    pub fn new(tle: &Tle) -> Result<Self, Sgp4Error> {
        let e0 = tle.eccentricity;
        if !(0.0..1.0).contains(&e0) {
            return Err(domain("eccentricity", e0, "1", "[0, 1)"));
        }
        if !(0.0..=180.0).contains(&tle.inclination_deg) {
            return Err(domain(
                "inclination",
                tle.inclination_deg,
                "deg",
                "[0, 180]",
            ));
        }
        if tle.mean_motion_rev_day.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
            return Err(domain(
                "mean motion",
                tle.mean_motion_rev_day,
                "rev/day",
                "> 0",
            ));
        }
        // S-0a: degrees to radians, rev/day to rad/min
        let i0 = tle.inclination_deg.to_radians();
        let node0 = tle.raan_deg.to_radians();
        let omega0 = tle.arg_perigee_deg.to_radians();
        let m0 = tle.mean_anomaly_deg.to_radians();
        let n0 = tle.mean_motion_rev_day * TAU / MINUTES_PER_DAY;
        let bstar = tle.bstar_per_er;

        let theta = i0.cos(); // S-10
        let sin_i0 = i0.sin();
        let theta2 = theta * theta;
        let beta0_2 = 1.0 - e0 * e0;
        let beta0_3 = beta0_2 * beta0_2.sqrt(); // S-12: beta0 = sqrt(1 - e0^2)

        // S-1 to S-6: recovery of the original mean motion and semi-major axis
        let a1 = (XKE / n0).powf(2.0 / 3.0);
        let d1 = 1.5 * K2 / (a1 * a1) * (3.0 * theta2 - 1.0) / beta0_3;
        let a0 = a1 * (1.0 - d1 / 3.0 - d1 * d1 - 134.0 / 81.0 * d1 * d1 * d1);
        let del0 = 1.5 * K2 / (a0 * a0) * (3.0 * theta2 - 1.0) / beta0_3;
        let n0dd = n0 / (1.0 + del0);
        let a0dd = a0 / (1.0 - del0);

        // branch test: period from the recovered mean motion (STR#3 pp. 1-2)
        let period_min = TAU / n0dd;
        if period_min >= DEEP_SPACE_PERIOD_MIN {
            return Err(Sgp4Error::DeepSpaceUnsupported { period_min });
        }

        // S-7 to S-9: perigee-dependent s and (q0 - s)^4
        let perigee_height_km = (a0dd * (1.0 - e0) - AE) * XKMPER_KM;
        let s_std = s_er();
        let qoms_std = qoms2t_er4();
        let (s, qoms) = if perigee_height_km < 156.0 {
            let s_star = if perigee_height_km < 98.0 {
                20.0 / XKMPER_KM + AE // S-8
            } else {
                a0dd * (1.0 - e0) - s_std + AE // S-7
            };
            let q = qoms_std.sqrt().sqrt() + s_std - s_star; // S-9
            (s_star, q * q * q * q)
        } else {
            (s_std, qoms_std)
        };

        // S-11, S-13
        let xi = 1.0 / (a0dd - s);
        let eta = a0dd * e0 * xi;
        let eta2 = eta * eta;
        if eta >= 1.0 {
            return Err(Sgp4Error::Unsettled {
                item: "error and decay thresholds",
                detail: format!("eta = {eta} >= 1 makes (1 - eta^2)^(-7/2) undefined"),
            });
        }
        if e0 <= 0.0 {
            return Err(Sgp4Error::Unsettled {
                item: "low-eccentricity drag guard",
                detail: "e0 = 0 makes C3 and delta M undefined (S-16, S-26)".to_string(),
            });
        }
        let one_m_eta2 = 1.0 - eta2;
        let psi = one_m_eta2.powf(-3.5);
        let xi4 = xi * xi * xi * xi;
        let qx4 = qoms * xi4;

        // S-14, S-15
        let c2 = qx4
            * n0dd
            * psi
            * (a0dd * (1.0 + 1.5 * eta2 + 4.0 * e0 * eta + e0 * eta2 * eta)
                + 1.5 * K2 * xi / one_m_eta2
                    * (-0.5 + 1.5 * theta2)
                    * (8.0 + 24.0 * eta2 + 3.0 * eta2 * eta2));
        let c1 = bstar * c2;
        // S-16
        let c3 = qx4 * xi * A30 * n0dd * AE * sin_i0 / (K2 * e0);
        // S-17
        let c4 = 2.0
            * n0dd
            * qx4
            * a0dd
            * beta0_2
            * psi
            * ((2.0 * eta * (1.0 + e0 * eta) + 0.5 * e0 + 0.5 * eta2 * eta)
                - 2.0 * K2 * xi / (a0dd * one_m_eta2)
                    * (3.0
                        * (1.0 - 3.0 * theta2)
                        * (1.0 + 1.5 * eta2 - 2.0 * e0 * eta - 0.5 * e0 * eta2 * eta)
                        + 0.75
                            * (1.0 - theta2)
                            * (2.0 * eta2 - e0 * eta - e0 * eta2 * eta)
                            * (2.0 * omega0).cos()));
        // S-18
        let c5 =
            2.0 * qx4 * a0dd * beta0_2 * psi * (1.0 + 2.75 * eta * (eta + e0) + e0 * eta2 * eta);
        // S-19 to S-21
        let c1_2 = c1 * c1;
        let d2 = 4.0 * a0dd * xi * c1_2;
        let d3 = 4.0 / 3.0 * a0dd * xi * xi * (17.0 * a0dd + s) * c1_2 * c1;
        let d4 = 2.0 / 3.0 * a0dd * xi * xi * xi * (221.0 * a0dd + 31.0 * s) * c1_2 * c1_2;

        // secular rates, brackets of S-22 to S-24
        let a2 = a0dd * a0dd;
        let a4 = a2 * a2;
        let b4 = beta0_2 * beta0_2;
        let b7 = b4 * beta0_3;
        let b8 = b4 * b4;
        let theta4 = theta2 * theta2;
        let mdot = (1.0
            + 3.0 * K2 * (-1.0 + 3.0 * theta2) / (2.0 * a2 * beta0_3)
            + 3.0 * K2 * K2 * (13.0 - 78.0 * theta2 + 137.0 * theta4) / (16.0 * a4 * b7))
            * n0dd;
        let omegadot = (-3.0 * K2 * (1.0 - 5.0 * theta2) / (2.0 * a2 * b4)
            + 3.0 * K2 * K2 * (7.0 - 114.0 * theta2 + 395.0 * theta4) / (16.0 * a4 * b8)
            + 5.0 * K4 * (3.0 - 36.0 * theta2 + 49.0 * theta4) / (4.0 * a4 * b8))
            * n0dd;
        let nodedot = (-3.0 * K2 * theta / (a2 * b4)
            + 3.0 * K2 * K2 * (4.0 * theta - 19.0 * theta2 * theta) / (2.0 * a4 * b8)
            + 5.0 * K4 * theta * (3.0 - 7.0 * theta2) / (2.0 * a4 * b8))
            * n0dd;
        // S-29 coefficient of C1 (t - t0)^2
        let node_drag_coef = -10.5 * n0dd * K2 * theta / (a2 * beta0_2) * c1;

        Ok(Self {
            tle: *tle,
            i0,
            node0,
            omega0,
            m0,
            e0,
            bstar,
            n0dd,
            a0dd,
            theta,
            sin_i0,
            xi,
            eta,
            qoms,
            c1,
            c3,
            c4,
            c5,
            d2,
            d3,
            d4,
            mdot,
            omegadot,
            nodedot,
            node_drag_coef,
            perigee_height_km,
            simplified: perigee_height_km < 220.0,
        })
    }

    /// The TLE this propagator was built from.
    #[must_use]
    pub const fn tle(&self) -> &Tle {
        &self.tle
    }

    /// Epoch perigee height, km, `(a''₀(1 − e₀) − a_E)·XKMPER` (sgp4-spec §15.2 reading).
    #[must_use]
    pub const fn perigee_height_km(&self) -> f64 {
        self.perigee_height_km
    }

    /// Whether the simplified-drag form applies (epoch perigee height below 220 km, STR#3 p. 12).
    #[must_use]
    pub const fn simplified_drag(&self) -> bool {
        self.simplified
    }

    /// Recovered (Brouwer) mean motion `n''₀`, rad/min (S-5).
    #[must_use]
    pub const fn recovered_mean_motion_rad_min(&self) -> f64 {
        self.n0dd
    }

    /// TEME position and velocity `tsince_min` minutes after the TLE epoch (S-22 to S-42, S-0b).
    ///
    /// # Warning
    ///
    /// Results are validated only for the four in-scope verification cases (catalogue numbers 5,
    /// 6251, 29238 and 88888 of Vallado et al. 2006, Appendix E: positions within 1 × 10⁻⁶ km and
    /// velocities within 2 × 10⁻⁹ km/s), over their printed time spans. An `Ok` result is **not**
    /// evidence that the state is right. These regimes are unsupported, and the crate does not
    /// detect them; it returns `FA-E1804` only where an equation becomes undefined, and otherwise
    /// returns a state:
    ///
    /// * very low eccentricity, where the Appendix E mode zeroes some drag terms (threshold and
    ///   terms unknown; case 28057, `e₀` = 8.84 × 10⁻⁵, gives `Ok` states off by up to
    ///   1.45 × 10⁻⁵ km);
    /// * decay and re-entry: there is no decay check, so states below the Earth's surface are
    ///   returned as `Ok` (case 29141 is off by 30.67 km at 420 min, and at its requested stop,
    ///   440 min, `|r|` is below the Earth's equatorial radius) until an equation becomes
    ///   undefined;
    /// * the "modified eccentricity too low" error trap (cases 22312 and 28350 stop with
    ///   `FA-E1804` when the mean eccentricity turns negative, not where Appendix E stops);
    /// * sub-orbital element sets (case 28872 is refused at initialisation only because `η ≥ 1`);
    /// * whatever option 'a' of the Appendix E mode changes;
    /// * the deep-space branch (refused by [`Sgp4::new`] with `FA-E1803`);
    /// * inclinations within about 0.007° of 180°, where the denominator of S-35b is clamped
    ///   ([`INCLINATION_180_GUARD`]): finite, but not checked against any reference;
    /// * times far beyond the printed spans (at most 4320 min from epoch in the in-scope cases).
    ///
    /// # Errors
    /// [`Sgp4Error::NonFinite`] for a non-finite time or result; [`Sgp4Error::Unsettled`] where
    /// the equations become undefined and the Appendix E mode's error or decay trap applies with
    /// a threshold the sources do not give (eccentricity leaving `[0, 1)`, `a ≤ 0`, `p_L ≤ 0` or
    /// `r ≤ 0`); [`Sgp4Error::KeplerNoConvergence`].
    #[allow(
        clippy::too_many_lines,
        reason = "one equation block, S-22 to S-42, in print order"
    )]
    pub fn propagate(&self, tsince_min: f64) -> Result<TemeState, Sgp4Error> {
        if !tsince_min.is_finite() {
            return Err(Sgp4Error::NonFinite {
                quantity: "time since epoch",
            });
        }
        let t = tsince_min;
        let t2 = t * t;
        let (e0, n0dd, a0dd, c1) = (self.e0, self.n0dd, self.a0dd, self.c1);

        // S-22 to S-24
        let m_df = self.m0 + self.mdot * t;
        let omega_df = self.omega0 + self.omegadot * t;
        let node_df = self.node0 + self.nodedot * t;
        // S-29
        let node = node_df + self.node_drag_coef * t2;

        let (omega, e, a, l) = if self.simplified {
            let a = a0dd * (1.0 - c1 * t) * (1.0 - c1 * t);
            let e = e0 - self.bstar * self.c4 * t;
            let l = m_df + omega_df + node + n0dd * (1.5 * c1 * t2);
            (omega_df, e, a, l)
        } else {
            // S-25, S-26
            let d_omega = self.bstar * self.c3 * self.omega0.cos() * t;
            let one_m = 1.0 + self.eta * m_df.cos();
            let one_0 = 1.0 + self.eta * self.m0.cos();
            let d_m = -2.0 / 3.0 * self.qoms * self.bstar * self.xi.powi(4) * AE / (e0 * self.eta)
                * (one_m * one_m * one_m - one_0 * one_0 * one_0);
            // S-27, S-28
            let mp = m_df + d_omega + d_m;
            let omega = omega_df - d_omega - d_m;
            // S-30
            let e =
                e0 - self.bstar * self.c4 * t - self.bstar * self.c5 * (mp.sin() - self.m0.sin());
            // S-31
            let (d2, d3, d4) = (self.d2, self.d3, self.d4);
            let t3 = t2 * t;
            let t4 = t3 * t;
            let br = 1.0 - c1 * t - d2 * t2 - d3 * t3 - d4 * t4;
            let a = a0dd * br * br;
            // S-32
            let c1_2 = c1 * c1;
            let l = mp
                + omega
                + node
                + n0dd
                    * (1.5 * c1 * t2
                        + (d2 + 2.0 * c1_2) * t3
                        + 0.25 * (3.0 * d3 + 12.0 * c1 * d2 + 10.0 * c1_2 * c1) * t4
                        + 0.2
                            * (3.0 * d4
                                + 12.0 * c1 * d3
                                + 6.0 * d2 * d2
                                + 30.0 * c1_2 * d2
                                + 15.0 * c1_2 * c1_2)
                            * t4
                            * t);
            (omega, e, a, l)
        };

        if !(0.0..1.0).contains(&e) {
            return Err(Sgp4Error::Unsettled {
                item: "error and decay thresholds",
                detail: format!("mean eccentricity e = {e} at t = {t} min is outside [0, 1)"),
            });
        }
        if a.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
            return Err(Sgp4Error::Unsettled {
                item: "error and decay thresholds",
                detail: format!("semi-major axis a = {a} er at t = {t} min"),
            });
        }
        // S-33, S-34
        let beta2 = 1.0 - e * e;
        let n = XKE / (a * a.sqrt());

        // S-35: long-period periodics
        let one_p_theta = guarded_one_plus_theta(self.theta);
        let a_xn = e * omega.cos();
        let l_l = A30 * self.sin_i0 / (8.0 * K2 * a * beta2)
            * a_xn
            * ((3.0 + 5.0 * self.theta) / one_p_theta);
        let a_ynl = A30 * self.sin_i0 / (4.0 * K2 * a * beta2);
        let l_t = l + l_l;
        let a_yn = e * omega.sin() + a_ynl;

        // S-36: Kepler's equation for E + omega
        let u_cap = (l_t - node) % TAU;
        let mut ew = u_cap;
        let mut converged = false;
        let mut step = 0.0;
        for _ in 0..KEPLER_MAX_ITERATIONS {
            let (s_ew, c_ew) = ew.sin_cos();
            step = (u_cap - a_yn * c_ew + a_xn * s_ew - ew) / (-a_yn * s_ew - a_xn * c_ew + 1.0);
            step = step.clamp(-KEPLER_MAX_STEP, KEPLER_MAX_STEP);
            ew += step;
            if step.abs() < KEPLER_TOLERANCE {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(Sgp4Error::KeplerNoConvergence { last_step: step });
        }

        // S-37: short-period preliminaries
        let (s_ew, c_ew) = ew.sin_cos();
        let ecos_e = a_xn * c_ew + a_yn * s_ew;
        let esin_e = a_xn * s_ew - a_yn * c_ew;
        let el2 = a_xn * a_xn + a_yn * a_yn;
        let p_l = a * (1.0 - el2);
        if p_l.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
            return Err(Sgp4Error::Unsettled {
                item: "error and decay thresholds",
                detail: format!("semi-latus rectum p_L = {p_l} er at t = {t} min"),
            });
        }
        let r = a * (1.0 - ecos_e);
        if r.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
            return Err(Sgp4Error::Unsettled {
                item: "error and decay thresholds",
                detail: format!("radius r = {r} er at t = {t} min"),
            });
        }
        let rdot = XKE * a.sqrt() / r * esin_e;
        let rfdot = XKE * p_l.sqrt() / r;
        let sqrt_1_el2 = (1.0 - el2).sqrt();
        let cos_u = a / r * (c_ew - a_xn + a_yn * esin_e / (1.0 + sqrt_1_el2));
        let sin_u = a / r * (s_ew - a_yn - a_xn * esin_e / (1.0 + sqrt_1_el2));
        let u = sin_u.atan2(cos_u);

        // S-38: short-period terms
        let theta2 = self.theta * self.theta;
        let (sin_2u, cos_2u) = (2.0 * u).sin_cos();
        let p_l2 = p_l * p_l;
        let d_r = K2 / (2.0 * p_l) * (1.0 - theta2) * cos_2u;
        let d_u = -K2 / (4.0 * p_l2) * (7.0 * theta2 - 1.0) * sin_2u;
        let d_node = 3.0 * K2 * self.theta / (2.0 * p_l2) * sin_2u;
        let d_i = 3.0 * K2 * self.theta / (2.0 * p_l2) * self.sin_i0 * cos_2u;
        let d_rdot = -K2 * n / p_l * (1.0 - theta2) * sin_2u;
        let d_rfdot = K2 * n / p_l * ((1.0 - theta2) * cos_2u - 1.5 * (1.0 - 3.0 * theta2));

        // S-39: osculating quantities
        let r_k = r * (1.0 - 1.5 * K2 * sqrt_1_el2 / p_l2 * (3.0 * theta2 - 1.0)) + d_r;
        let u_k = u + d_u;
        let node_k = node + d_node;
        let i_k = self.i0 + d_i;
        let rdot_k = rdot + d_rdot;
        let rfdot_k = rfdot + d_rfdot;

        // S-40, S-41: orientation vectors
        let (s_uk, c_uk) = u_k.sin_cos();
        let (s_nk, c_nk) = node_k.sin_cos();
        let (s_ik, c_ik) = i_k.sin_cos();
        let m_vec = [-s_nk * c_ik, c_nk * c_ik, s_ik];
        let n_vec = [c_nk, s_nk, 0.0];
        let mut position_km = [0.0; 3];
        let mut velocity_km_s = [0.0; 3];
        let vscale = XKMPER_KM / 60.0;
        for (k, (m, nv)) in m_vec.iter().zip(n_vec.iter()).enumerate() {
            let u_vec = m * s_uk + nv * c_uk;
            let v_vec = m * c_uk - nv * s_uk;
            // S-42 and S-0b
            if let (Some(p), Some(v)) = (position_km.get_mut(k), velocity_km_s.get_mut(k)) {
                *p = XKMPER_KM * r_k * u_vec;
                *v = vscale * (rdot_k * u_vec + rfdot_k * v_vec);
            }
        }
        if !position_km
            .iter()
            .chain(velocity_km_s.iter())
            .all(|x| x.is_finite())
        {
            return Err(Sgp4Error::NonFinite {
                quantity: "TEME state",
            });
        }
        Ok(TemeState {
            position_km,
            velocity_km_s,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Appendix C example TLE of Vallado et al. (2006), p. 32, used only as a carrier of plausible
    // near-Earth elements; its inclination is overwritten and no expected value is taken from it.
    const L1: &str = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753";
    const L2: &str = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667";

    /// The guard is the derived `√ε / 2` (= 2⁻²⁷) exactly.
    /// Verifies: CLK-007
    #[test]
    fn guard_is_half_sqrt_epsilon() {
        assert_eq!(
            INCLINATION_180_GUARD.to_bits(),
            (0.5 * f64::EPSILON.sqrt()).to_bits()
        );
        // At the guard the relative rounding error (ε/2)/(1 + θ) equals √ε.
        let rel = 0.5 * f64::EPSILON / INCLINATION_180_GUARD;
        assert_eq!(rel.to_bits(), f64::EPSILON.sqrt().to_bits());
    }

    /// Below the guard the denominator is clamped; at and above it, `1 + θ` is used unchanged.
    /// Verifies: CLK-007
    #[test]
    fn denominator_clamps_only_below_the_guard() {
        assert_eq!(
            guarded_one_plus_theta(-1.0).to_bits(),
            INCLINATION_180_GUARD.to_bits()
        );
        let below = -1.0 + 0.5 * INCLINATION_180_GUARD;
        assert_eq!(
            guarded_one_plus_theta(below).to_bits(),
            INCLINATION_180_GUARD.to_bits()
        );
        let above = -1.0 + 2.0 * INCLINATION_180_GUARD;
        assert_eq!(
            guarded_one_plus_theta(above).to_bits(),
            (1.0 + above).to_bits()
        );
        assert_eq!(guarded_one_plus_theta(0.0).to_bits(), 1.0_f64.to_bits());
    }

    /// Inclinations inside the clamped band (180° exactly, where `1 + cos i₀` is 0 in `f64`, and
    /// two TLE-representable values next to it) give finite TEME states over a day.
    /// Verifies: CLK-007
    #[test]
    fn inclinations_within_the_guard_of_180_deg_propagate_finitely() {
        let base = Tle::parse(L1, L2).unwrap();
        let band_edge_deg = 180.0 - (2.0 * INCLINATION_180_GUARD).sqrt().to_degrees(); // lint: allow-literal(180° is the singular inclination under test, not an oracle)
        let inside_band = [180.0, 179.9999, 179.999]; // lint: allow-literal(inclinations inside the guard band, inputs not oracles)
        for inclination_deg in inside_band {
            assert!(inclination_deg > band_edge_deg);
            let theta = inclination_deg.to_radians().cos();
            assert!(1.0 + theta < INCLINATION_180_GUARD, "{inclination_deg}");
            let tle = Tle {
                inclination_deg,
                ..base
            };
            let sgp4 = Sgp4::new(&tle).unwrap();
            for step in 0..=24 {
                let t = f64::from(step) * 60.0; // lint: allow-literal(60 min sampling step)
                let s = sgp4.propagate(t).unwrap();
                assert!(
                    s.position_km
                        .iter()
                        .chain(s.velocity_km_s.iter())
                        .all(|x| x.is_finite()),
                    "{inclination_deg} deg at {t} min: {s:?}"
                );
            }
        }
    }

    /// Largest TEME position difference, km, between a propagator and the Appendix E rows of
    /// one catalogue number (golden table `tests/goldens/sgp4-aiaa2006-tcppver.csv`).
    #[allow(
        clippy::indexing_slicing,
        reason = "golden-table columns; a short row is a test failure"
    )]
    fn max_position_diff_km(sgp4: &Sgp4, satnum: &str) -> f64 {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/goldens/sgp4-aiaa2006-tcppver.csv");
        let text = std::fs::read_to_string(path).unwrap();
        let mut dp = 0.0_f64;
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let r: Vec<&str> = line.split(',').collect();
            if r[1] != satnum {
                continue;
            }
            let f = |i: usize| -> f64 { r[i].parse().unwrap() };
            let s = sgp4.propagate(f(2)).unwrap();
            for k in 0..3 {
                dp = dp.max((s.position_km[k] - f(3 + k)).abs());
            }
        }
        dp
    }

    /// How large an error in `D₃` (S-20) the in-scope vectors detect.
    ///
    /// Of the four in-scope cases only 6251 exercises `D₃`: 29238 and 88888 take the
    /// simplified-drag form (perigee below 220 km), which drops it, and for case 5 (`B*` ≈ 2.8 ×
    /// 10⁻⁵) `D₃ ∝ C₁³` is too small to move any printed digit. For 6251 the whole `D₃`
    /// contribution is about 4.3 × 10⁻⁶ km over its 25 rows, so the 1 × 10⁻⁶ km position budget
    /// detects a relative error in `D₃` only above roughly 23 %. Dropping `D₃`, or scaling it by
    /// 0.6 or 1.4, is detected; **a 2.5 % change (about 1 × 10⁻⁷ km) is not**, and no in-scope
    /// vector can detect it at the registered budget. The test perturbs the private field of a
    /// built propagator, so production code is unchanged. The undetected band is pinned so that
    /// it is revisited when a deferred case or another reference exercises `D₃`.
    ///
    /// Verifies: CLK-007
    #[test]
    fn d3_sensitivity_of_the_in_scope_vectors() {
        const L1_6251: &str =
            "1 06251U 62025E   06176.82412014  .00008885  00000-0  12808-3 0  3985";
        const L2_6251: &str =
            "2 06251  58.0579  54.0425 0030035 139.1568 221.1854 15.56387291  6774";
        let base = Sgp4::new(&Tle::parse(L1_6251, L2_6251).unwrap()).unwrap();
        assert!(!base.simplified_drag());
        let vectors = ferroastro_vectors::VectorSet::load_canonical().unwrap();
        let budget = vectors.get("SGP4-AIAA2006-06251-POS-MAX-DIFF").unwrap();
        let detected = |scale: f64| {
            let mut p = base;
            p.d3 *= scale;
            let dp = max_position_diff_km(&p, "6251");
            println!("D3 x {scale}: max |dr| = {dp:.3e} km");
            budget.check(dp).is_err()
        };
        assert!(!detected(1.0));
        let detected_scales = [0.0, 0.6, 1.4]; // lint: allow-literal(perturbation factors of D3, not physical values)
        let blind_scales = [0.975, 1.025]; // lint: allow-literal(perturbation factors of D3, not physical values)
        for scale in detected_scales {
            assert!(detected(scale), "D3 x {scale} must be detected");
        }
        for scale in blind_scales {
            assert!(
                !detected(scale),
                "D3 x {scale}: the known blind spot has closed; update the docs"
            );
        }
    }
}
