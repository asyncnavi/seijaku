use crate::{envelope::smoothstep, oscillator::Phase, rng::Rng};

/// Slow random movement between -1 and 1. It glides to a new target over a random
/// time and has no fixed period.
#[derive(Clone, Debug)]
pub struct Drift {
    rng: Rng,
    seconds: (f32, f32),
    from: f32,
    to: f32,
    position: f32,
    step: f32,
}

impl Drift {
    pub fn new(seconds: (f32, f32), mut rng: Rng) -> Self {
        let from = rng.bipolar();
        Self { rng, seconds, from, to: from, position: 1.0, step: 0.0 }
    }

    /// Advance by `dt` seconds.
    pub fn next(&mut self, dt: f32) -> f32 {
        if self.position >= 1.0 {
            self.from = self.to;
            self.to = self.rng.bipolar();
            self.position = 0.0;
            self.step = 1.0 / self.rng.range(self.seconds).max(0.1);
        }
        self.position += self.step * dt;
        self.from + (self.to - self.from) * smoothstep(self.position)
    }
}

/// Sine low-frequency oscillator.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lfo {
    phase: Phase,
    step: u32,
}

impl Lfo {
    /// `rate` is how many times per second `next` will be called.
    pub fn new(hz: f32, rate: f32) -> Self {
        Self { phase: Phase::default(), step: Phase::step(hz, rate) }
    }

    pub fn next(&mut self) -> f32 {
        self.phase.advance(self.step);
        self.phase.sine()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drift_is_slow_bounded_and_keeps_moving() {
        let (dt, seconds) = (0.01, (20.0, 40.0));
        let mut d = Drift::new(seconds, Rng::new(2));
        let x: Vec<f32> = (0..100_000).map(|_| d.next(dt)).collect();
        assert!(x.iter().all(|v| v.abs() <= 1.0));
        // The steepest S-curve covers 2 units in 20 s with a peak slope of 1.5.
        let fastest = 2.0 / seconds.0 * 1.5 * dt * 1.01;
        assert!(x.windows(2).all(|w| (w[1] - w[0]).abs() <= fastest));
        let (lo, hi) = x.iter().fold((1.0f32, -1.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!(hi - lo > 1.2, "range {}", hi - lo);
    }

    #[test]
    fn lfo_has_the_requested_rate() {
        let mut l = Lfo::new(2.0, 1000.0);
        let x: Vec<f32> = (0..10_000).map(|_| l.next()).collect();
        let rises = x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((19..=20).contains(&rises), "{rises}");
    }
}
