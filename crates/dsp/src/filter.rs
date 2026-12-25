use crate::safe_cutoff;
use core::f64::consts::PI;

/// Fixed second-order filter using the W3C Audio EQ Cookbook formulas. State is
/// `f64` because low cutoffs lose precision in `f32`.
#[derive(Clone, Copy, Debug)]
pub struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

pub const BUTTERWORTH: f32 = core::f32::consts::FRAC_1_SQRT_2;

impl Biquad {
    pub const BYPASS: Self = Self { b: [1.0, 0.0, 0.0], a: [0.0; 2], z: [0.0; 2] };

    fn design(hz: f32, q: f32, sample_rate: f32, b: impl Fn(f64, f64) -> [f64; 3]) -> Self {
        let w = 2.0 * PI * f64::from(safe_cutoff(hz, sample_rate)) / f64::from(sample_rate);
        let alpha = w.sin() / (2.0 * f64::from(if q > 0.05 { q } else { 0.05 }));
        let a0 = 1.0 + alpha;
        Self { b: b(w.cos(), alpha).map(|x| x / a0), a: [-2.0 * w.cos() / a0, (1.0 - alpha) / a0], z: [0.0; 2] }
    }

    pub fn lowpass(hz: f32, q: f32, sample_rate: f32) -> Self {
        Self::design(hz, q, sample_rate, |c, _| [(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0])
    }

    pub fn highpass(hz: f32, q: f32, sample_rate: f32) -> Self {
        Self::design(hz, q, sample_rate, |c, _| [(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0])
    }

    /// Unity gain at the centre.
    pub fn bandpass(hz: f32, q: f32, sample_rate: f32) -> Self {
        Self::design(hz, q, sample_rate, |_, alpha| [alpha, 0.0, -alpha])
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let x = f64::from(x);
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        if y.abs() < 1e-18 {
            self.z = [0.0; 2];
        }
        y as f32
    }

    /// Power gain at a frequency.
    pub fn power(&self, hz: f32, sample_rate: f32) -> f64 {
        let w = 2.0 * PI * f64::from(hz) / f64::from(sample_rate);
        let mag = |c0: f64, c1: f64, c2: f64| {
            let re = c0 + c1 * w.cos() + c2 * (2.0 * w).cos();
            let im = c1 * w.sin() + c2 * (2.0 * w).sin();
            re * re + im * im
        };
        mag(self.b[0], self.b[1], self.b[2]) / mag(1.0, self.a[0], self.a[1])
    }
}

/// State-variable filter (trapezoidal). Stays stable while its cutoff moves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    g: f32,
    k: f32,
    z: [f32; 2],
}

pub struct SvfOut {
    pub low: f32,
    /// Unity gain at the centre.
    pub band: f32,
}

impl Svf {
    pub fn set(&mut self, hz: f32, q: f32, sample_rate: f32) {
        self.g = (core::f32::consts::PI * safe_cutoff(hz, sample_rate) / sample_rate).tan();
        self.k = 1.0 / if q > 0.05 { q } else { 0.05 };
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> SvfOut {
        let v3 = x - self.z[1];
        let a1 = 1.0 / (1.0 + self.g * (self.g + self.k));
        let v1 = a1 * (self.z[0] + self.g * v3);
        let v2 = self.z[1] + self.g * v1;
        self.z = [crate::flush(2.0 * v1 - self.z[0]), crate::flush(2.0 * v2 - self.z[1])];
        SvfOut { low: v2, band: v1 * self.k }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        rng::Rng,
        testing::{SR, power_at, render},
    };

    fn gain_db(hz: f32, mut f: impl FnMut(f32) -> f32) -> f64 {
        let mut n = 0u32;
        let x = render(1 << 16, || {
            n += 1;
            f((n as f32 * hz / SR * core::f32::consts::TAU).sin())
        });
        10.0 * (power_at(&x[1 << 15..], hz) * 2.0).log10()
    }

    #[test]
    fn responses_at_the_corner_and_beyond() {
        let q = BUTTERWORTH;
        let cases = [
            (Biquad::lowpass(1000.0, q, SR), [(100.0, 0.0), (1000.0, -3.0), (8000.0, -38.0)]),
            (Biquad::highpass(1000.0, q, SR), [(8000.0, 0.0), (1000.0, -3.0), (100.0, -40.0)]),
            (Biquad::bandpass(1000.0, 1.0, SR), [(1000.0, 0.0), (250.0, -11.8), (4000.0, -12.0)]),
        ];
        for (filter, points) in cases {
            for (hz, want) in points {
                let mut f = filter;
                let heard = gain_db(hz, |x| f.process(x));
                let predicted = 10.0 * filter.power(hz, SR).log10();
                assert!((heard - want).abs() < 1.0, "{hz} Hz: {heard} want {want}");
                assert!((heard - predicted).abs() < 0.3, "{hz} Hz: {heard} predicted {predicted}");
            }
        }
    }

    #[test]
    fn svf_agrees_with_the_biquad() {
        let (mut s, b) = (Svf::default(), Biquad::lowpass(900.0, BUTTERWORTH, SR));
        s.set(900.0, BUTTERWORTH, SR);
        for hz in [200.0, 900.0, 2500.0] {
            let got = gain_db(hz, |x| s.process(x).low);
            assert!((got - 10.0 * b.power(hz, SR).log10()).abs() < 0.5, "{hz}: {got}");
        }
    }

    #[test]
    fn svf_survives_violent_cutoff_changes() {
        let (mut s, mut r) = (Svf::default(), Rng::new(3));
        for _ in 0..200_000 {
            s.set(r.range((20.0, 20_000.0)), 4.0, SR);
            let y = s.process(r.bipolar()).low;
            assert!(y.is_finite() && y.abs() < 50.0, "{y}");
        }
    }

    #[test]
    fn invalid_parameters_stay_finite() {
        for hz in [f32::NAN, f32::INFINITY, -1.0, 0.0, 1e9] {
            for q in [f32::NAN, 0.0, -2.0] {
                for rate in [8_000.0, 48_000.0] {
                    let (mut b, mut s) = (Biquad::lowpass(hz, q, rate), Svf::default());
                    s.set(hz, q, rate);
                    let mut r = Rng::new(1);
                    for _ in 0..5_000 {
                        let x = r.bipolar();
                        assert!(b.process(x).is_finite() && s.process(x).low.is_finite());
                    }
                }
            }
        }
    }
}
