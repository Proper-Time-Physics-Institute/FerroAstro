// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//! The forward FFT used to find periodic terms for the Park-2017 fit, and a direct non-uniform DFT
//! power.
//!
//! The FFT is `ferro-fidelity-fft` (ferro-fidelity ADR-0015, ROADMAP 8.5; founder decision of
//! 2026-12-21, "Yes, switch"): radix-2 for `n = 2^k` with directly generated, accurate twiddles and a
//! fixed operation order without fused multiply-add, and a stated error bound. It replaces the
//! private radix-2 transform this module carried before (twiddles by recurrence, products fused),
//! whose bins differed from the new ones by rounding only.

use ferro_fidelity_fft::{Plan, plan_len, work_len};

/// In-place forward FFT `X_k = Σ_j x_j e^{−2πi jk/N}` of `re + i·im`, unscaled. The length must be
/// a power of two (the contract of the Park-2017 search, which zero-pads to `2^k`); other lengths
/// and mismatched lengths are left unchanged and `false` is returned.
///
/// Builds a fresh plan on every call; a caller transforming many vectors of one length builds a
/// `ferro_fidelity_fft::Plan` once instead, as [`crate::park2017::fft_frequencies`] does.
#[must_use]
pub fn fft_in_place(re: &mut [f64], im: &mut [f64]) -> bool {
    let n = re.len();
    if n != im.len() || !n.is_power_of_two() {
        return false;
    }
    let (Some(plen), Some(wlen)) = (plan_len(n), work_len(n)) else {
        return false;
    };
    let (mut plan, mut work) = (vec![0.0; plen], vec![0.0; wlen]);
    Plan::new(n, &mut plan, &mut work)
        .and_then(|p| p.forward(re, im, &mut work))
        .is_ok()
}

/// `|Σ_j y_j e^{−iωt_j}|²`, the direct (non-uniform) DFT power at angular frequency `omega`.
#[must_use]
pub fn dft_power(t: &[f64], y: &[f64], omega: f64) -> f64 {
    let (mut s, mut c) = (0.0, 0.0);
    for (tj, yj) in t.iter().zip(y) {
        let (sn, cs) = (omega * tj).sin_cos();
        s += yj * sn;
        c += yj * cs;
    }
    s.mul_add(s, c * c)
}

/// Maximise [`dft_power`] over `[lo, hi]` by golden-section search (`iters` iterations).
#[must_use]
#[expect(
    clippy::suboptimal_flops,
    reason = "bit-for-bit unchanged results on the toolchain bump: fused multiply-add would alter rounding (gh #23)"
)]
pub fn refine_peak(t: &[f64], y: &[f64], lo: f64, hi: f64, iters: usize) -> f64 {
    let g = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (lo, hi);
    let mut x1 = b - g * (b - a);
    let mut x2 = a + g * (b - a);
    let (mut f1, mut f2) = (dft_power(t, y, x1), dft_power(t, y, x2));
    for _ in 0..iters {
        if f1 < f2 {
            a = x1;
            x1 = x2;
            f1 = f2;
            x2 = a + g * (b - a);
            f2 = dft_power(t, y, x2);
        } else {
            b = x2;
            x2 = x1;
            f2 = f1;
            x1 = b - g * (b - a);
            f1 = dft_power(t, y, x1);
        }
    }
    f64::midpoint(a, b)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::suboptimal_flops, reason = "test fixtures favour readability")]
    use super::*;
    use std::f64::consts::TAU;

    /// The FFT equals a direct DFT, and the golden-section search finds an off-grid tone.
    ///
    /// Verifies: NUM-011
    #[test]
    fn fft_matches_direct_dft_and_peak_refines() {
        let n = 64;
        let x: Vec<f64> = (0..n)
            .map(|j| (f64::from(j) * 0.37).sin() + 0.25 * f64::from(j % 5)) // lint: allow-literal(math or algorithm fixture, not physics)
            .collect(); // lint: allow-literal(arbitrary test signal)
        let (mut re, mut im) = (x.clone(), vec![0.0; x.len()]);
        assert!(fft_in_place(&mut re, &mut im));
        for k in 0..n {
            let (mut sr, mut si) = (0.0, 0.0);
            for (j, xj) in x.iter().enumerate() {
                let a = -TAU * f64::from(k) * f64::from(u32::try_from(j).unwrap()) / f64::from(n);
                sr += xj * a.cos();
                si += xj * a.sin();
            }
            let k = usize::try_from(k).unwrap();
            assert!((re[k] - sr).abs() < 1e-11 && (im[k] - si).abs() < 1e-11); // lint: allow-literal(round-off bound for n = 64)
        }
        let mut odd = vec![0.0; 3];
        assert!(!fft_in_place(&mut odd.clone(), &mut odd));
        // A real cosine's periodogram peak is pulled by its negative-frequency image by
        // O(1/(ω T²)); with T = 2000 that is well below the asserted 1e-6.
        let t: Vec<f64> = (0..20_000).map(|j| f64::from(j) * 0.1).collect(); // lint: allow-literal(math or algorithm fixture, not physics)
        let w0 = 2.345; // lint: allow-literal(arbitrary off-grid test frequency)
        let y: Vec<f64> = t.iter().map(|tj| (w0 * tj + 0.3).cos()).collect(); // lint: allow-literal(arbitrary phase)
        let w = refine_peak(&t, &y, 2.344, 2.346, 80); // lint: allow-literal(bracket around the test frequency)
        assert!((w - w0).abs() < 1e-6, "{w}"); // lint: allow-literal(golden-section convergence)
    }
}
