//! Measurement helpers for tests.
pub const SR: f32 = 48_000.0;

pub fn render(n: usize, mut f: impl FnMut() -> f32) -> Vec<f32> {
    (0..n).map(|_| f()).collect()
}

pub fn total_power(x: &[f32]) -> f64 {
    x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64
}

/// Power of the sinusoid at `hz` (Hann window), at 48 kHz.
pub fn power_at(x: &[f32], hz: f32) -> f64 {
    let w = core::f64::consts::TAU * f64::from(hz) / f64::from(SR);
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let hann = 1.0 - (core::f64::consts::TAU * i as f64 / n).cos();
        let (s, c) = (w * i as f64).sin_cos();
        re += f64::from(*v) * hann * c;
        im += f64::from(*v) * hann * s;
    }
    2.0 * (re * re + im * im) / (n * n)
}

/// Power between two frequencies, from a pair of steep filters.
pub fn band_power(x: &[f32], low: f32, high: f32, rate: f32) -> f64 {
    use crate::filter::Biquad;
    let qs = [0.5098, 0.6013, 0.9000, 2.5629]; // Eighth-order Butterworth.
    let mut f: Vec<Biquad> = qs.iter().flat_map(|q| [Biquad::highpass(low, *q, rate), Biquad::lowpass(high, *q, rate)]).collect();
    let y: Vec<f32> = x.iter().map(|v| f.iter_mut().fold(*v, |s, f| f.process(s))).collect();
    total_power(&y[y.len() / 8..])
}
