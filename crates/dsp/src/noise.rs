use crate::{filter::Biquad, rng::Rng};
use core::f64::consts::PI;

const SECTIONS: usize = 10;

/// Noise with any power-density slope from 0 (white) to about -9 dB per octave,
/// including pink (-3) and brown (-6). A row of pole-zero pairs one octave apart
/// approximates the slope from 25 Hz to 12 kHz.
#[derive(Clone, Debug)]
pub struct TiltNoise {
    rng: Rng,
    sections: [Section; SECTIONS],
}

#[derive(Clone, Copy, Debug, Default)]
struct Section {
    b: [f64; 2],
    a: f64,
    z: f64,
}

impl TiltNoise {
    pub fn new(slope_db_per_octave: f32, sample_rate: f32, rng: Rng) -> Self {
        let slope = f64::from(slope_db_per_octave.clamp(-9.0, 0.0));
        let rate = f64::from(sample_rate);
        let warp = |hz: f64| (PI * hz.min(rate * 0.45) / rate).tan();
        let mut sections = [Section::default(); SECTIONS];
        for (i, s) in sections.iter_mut().enumerate() {
            let pole_hz = 25.0 * f64::powi(2.0, i as i32);
            let (p, z) = (warp(pole_hz), warp(pole_hz * f64::powf(2.0, -slope / 6.0206)));
            // Unity gain at 0 Hz.
            let g = p / z;
            *s = Section { b: [g * (z + 1.0) / (p + 1.0), g * (z - 1.0) / (p + 1.0)], a: (p - 1.0) / (p + 1.0), z: 0.0 };
        }
        Self { rng, sections }
    }

    #[inline]
    pub fn process(&mut self) -> f32 {
        let mut x = f64::from(self.rng.bipolar());
        for s in &mut self.sections {
            let y = s.b[0] * x + s.z;
            s.z = s.b[1] * x - s.a * y;
            x = y;
        }
        x as f32
    }

    fn power(&self, hz: f64, rate: f64) -> f64 {
        let w = 2.0 * PI * hz / rate;
        let mag = |c0: f64, c1: f64| c0 * c0 + c1 * c1 + 2.0 * c0 * c1 * w.cos();
        self.sections.iter().map(|s| mag(s.b[0], s.b[1]) / mag(1.0, s.a)).product()
    }

    /// Gain that brings this noise to an RMS of 1 after the given filters.
    pub fn unit_gain(&self, filters: &[Biquad], sample_rate: f32) -> f32 {
        let rate = f64::from(sample_rate);
        let (low, steps) = (10.0f64, 240);
        let ratio = (rate / 2.0 / low).powf(1.0 / f64::from(steps));
        let mean: f64 = (0..steps)
            .map(|i| {
                let hz = low * ratio.powf(f64::from(i) + 0.5);
                let shape: f64 = filters.iter().map(|f| f.power(hz as f32, sample_rate)).product();
                self.power(hz, rate) * shape * hz * ratio.ln()
            })
            .sum::<f64>()
            / (rate / 2.0);
        // White input is uniform in -1..1, so its power is 1/3.
        (3.0 / mean.max(1e-12)).sqrt() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        filter::BUTTERWORTH,
        testing::{band_power, render, total_power},
    };

    #[test]
    fn slopes_are_accurate_at_common_sample_rates() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for slope in [0.0, -3.0, -4.5, -6.0, -8.0] {
                let mut n = TiltNoise::new(slope, rate, Rng::new(11));
                let x = render(1 << 20, || n.process());
                // Octave-band level changes by slope + 3 dB for each octave.
                let db = |lo: f32| 10.0 * band_power(&x, lo, lo * 2.0, rate).log10();
                let got = (db(4000.0) - db(125.0)) / 5.0 - 3.0103;
                assert!((got - f64::from(slope)).abs() < 0.35, "{rate}: {got} want {slope}");
            }
        }
    }

    #[test]
    fn unit_gain_normalises_filtered_noise() {
        for slope in [0.0, -4.5, -8.0] {
            let rate = 48_000.0;
            let f = [Biquad::highpass(190.0, BUTTERWORTH, rate), Biquad::lowpass(5000.0, BUTTERWORTH, rate)];
            let mut n = TiltNoise::new(slope, rate, Rng::new(5));
            let g = n.unit_gain(&f, rate);
            let mut live = f;
            let x = render(1 << 19, || live.iter_mut().fold(n.process() * g, |x, f| f.process(x)));
            let rms = total_power(&x).sqrt();
            assert!((rms - 1.0).abs() < 0.05, "slope {slope}: rms {rms}");
        }
    }
}
