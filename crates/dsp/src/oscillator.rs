use core::f32::consts::TAU;

const TURN: f32 = 4_294_967_296.0;
const TURNS_PER_RADIAN: f64 = 4_294_967_296.0 / core::f64::consts::TAU;

/// Position in a cycle. All of `u32` is one turn, so wrapping is exact, never
/// drifts, and harmonic `k` is a wrapping multiplication by `k`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Phase(pub u32);

impl Phase {
    /// Phase step per sample. Frequencies outside `0..Nyquist` become silence.
    pub fn step(hz: f32, sample_rate: f32) -> u32 {
        let turns = hz / sample_rate;
        if turns > 0.0 && turns < 0.5 { (turns * TURN) as u32 } else { 0 }
    }

    #[inline]
    pub fn advance(&mut self, step: u32) {
        self.0 = self.0.wrapping_add(step);
    }

    #[inline]
    pub fn sine(self) -> f32 {
        let t = self.0 as i32 as f32 / TURN;
        let t = if t > 0.25 {
            0.5 - t
        } else if t < -0.25 {
            -0.5 - t
        } else {
            t
        };
        let x = t * TAU;
        let q = x * x;
        x * (1.0 - q / 6.0 * (1.0 - q / 20.0 * (1.0 - q / 42.0 * (1.0 - q / 72.0))))
    }

    /// Sine of this phase moved by `radians`, for phase modulation.
    #[inline]
    pub fn sine_plus(self, radians: f32) -> f32 {
        Phase(self.0.wrapping_add((f64::from(radians) * TURNS_PER_RADIAN) as i64 as u32)).sine()
    }

    #[inline]
    pub fn harmonic(self, k: u32) -> f32 {
        Phase(self.0.wrapping_mul(k)).sine()
    }

    /// Not band-limited. Harmonics fall 12 dB per octave, so use it for low notes.
    #[inline]
    pub fn triangle(self) -> f32 {
        let t = self.0.wrapping_add(1 << 30) as f32 / TURN;
        1.0 - 4.0 * (t - 0.5).abs()
    }

    /// Two-sample PolyBLEP sawtooth.
    #[inline]
    pub fn saw(self, step: u32) -> f32 {
        let (t, dt) = (self.0 as f32 / TURN, step as f32 / TURN);
        2.0 * t - 1.0 - blep(t, dt)
    }

    /// Two-sample PolyBLEP square.
    #[inline]
    pub fn square(self, step: u32) -> f32 {
        let (t, dt) = (self.0 as f32 / TURN, step as f32 / TURN);
        let half = self.0.wrapping_add(1 << 31) as f32 / TURN;
        (if t < 0.5 { 1.0 } else { -1.0 }) + blep(t, dt) - blep(half, dt)
    }
}

#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SR, power_at, render, total_power};

    fn tone(hz: f32, f: impl Fn(Phase, u32) -> f32) -> Vec<f32> {
        let (mut p, step) = (Phase::default(), Phase::step(hz, SR));
        render(1 << 16, || {
            let y = f(p, step);
            p.advance(step);
            y
        })
    }

    #[test]
    fn sine_matches_the_standard_library() {
        for i in 0..10_000u32 {
            let p = i.wrapping_mul(429_497);
            let want = (f64::from(p) / 4_294_967_296.0 * core::f64::consts::TAU).sin() as f32;
            assert!((Phase(p).sine() - want).abs() < 1e-5, "{p}");
        }
    }

    #[test]
    fn harmonics_have_textbook_levels() {
        let hz = 375.0;
        type Case = (fn(Phase, u32) -> f32, [f32; 3]);
        let cases: [Case; 3] = [
            (|p, _| p.triangle(), [0.0, 1.0 / 9.0, 1.0 / 25.0]),
            (|p, s| p.saw(s), [0.5, 1.0 / 3.0, 0.2]),
            (|p, s| p.square(s), [0.0, 1.0 / 3.0, 0.2]),
        ];
        for (n, (wave, want)) in cases.iter().enumerate() {
            let x = tone(hz, wave);
            let fundamental = power_at(&x, hz).sqrt();
            for (k, w) in [2.0, 3.0, 5.0].iter().zip(want) {
                let got = power_at(&x, hz * k).sqrt() / fundamental;
                assert!((got - f64::from(*w)).abs() < 0.01, "wave {n} harmonic {k}: {got} want {w}");
            }
        }
    }

    #[test]
    fn polyblep_reduces_aliasing_by_at_least_10_db() {
        let hz = 1701.0;
        let alias = |x: &[f32]| {
            let harmonics: f64 = (1..=14).map(|k| power_at(x, hz * k as f32)).sum();
            (total_power(x) - harmonics).max(1e-12)
        };
        let clean = alias(&tone(hz, |p, s| p.saw(s)));
        let naive = alias(&tone(hz, |p, _| p.0 as f32 / TURN * 2.0 - 1.0));
        assert!(naive / clean > 10.0, "naive {naive:e} polyblep {clean:e}");
    }

    #[test]
    fn invalid_frequencies_are_silent() {
        for hz in [0.0, -5.0, f32::NAN, f32::INFINITY, SR] {
            assert_eq!(Phase::step(hz, SR), 0);
        }
    }

    #[test]
    fn phase_modulation_matches_the_formula() {
        let mut p = Phase::default();
        for i in 0..2_000 {
            let x = i as f64 * core::f64::consts::TAU / 97.3;
            let y = p.sine_plus(1.4 * p.sine());
            assert!((f64::from(y) - (x + 1.4 * x.sin()).sin()).abs() < 1e-3, "{i}");
            p.advance(Phase::step(1.0, 97.3));
        }
    }
}
