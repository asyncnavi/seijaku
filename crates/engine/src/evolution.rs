//! Slow change across a session.

use dsp::{envelope::smoothstep, modulation::Drift, rng::Rng};

/// What a lane moves. The unit is given for each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// Bed level above 600 Hz, in dB.
    BedTone,
    /// Pad cutoff, in octaves.
    PadCutoff,
}

const TARGETS: usize = 2;

/// Times are in minutes from the start of the session.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// Smooth random movement that never stops.
    Wander { every: (f32, f32) },
    /// Rises to a peak, then returns and stays.
    Hill { start: f32, peak: f32, end: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub target: Target,
    pub shape: Shape,
    /// Largest change, in the unit of the target.
    pub depth: f32,
}

pub const LANES: usize = 3;

#[derive(Clone, Debug)]
pub struct Evolution {
    lanes: [Option<(Lane, Drift)>; LANES],
    values: [f32; TARGETS],
}

impl Evolution {
    pub fn new(lanes: &[Lane], rng: &Rng) -> Self {
        let lanes = core::array::from_fn(|i| {
            let lane = *lanes.get(i)?;
            let every = match lane.shape {
                Shape::Wander { every } => every,
                Shape::Hill { .. } => (1.0, 1.0),
            };
            Some((lane, Drift::new((every.0 * 60.0, every.1 * 60.0), rng.fork(i as u64))))
        });
        Self { lanes, values: [0.0; TARGETS] }
    }

    /// `seconds` is the session time and `dt` the time since the last call.
    pub fn update(&mut self, seconds: f64, dt: f32) {
        self.values = [0.0; TARGETS];
        let minutes = (seconds / 60.0) as f32;
        for (lane, drift) in self.lanes.iter_mut().flatten() {
            let amount = match lane.shape {
                Shape::Wander { .. } => drift.next(dt),
                Shape::Hill { start, peak, end } => {
                    smoothstep((minutes - start) / (peak - start)) - smoothstep((minutes - peak) / (end - peak))
                }
            };
            self.values[lane.target as usize] += amount * lane.depth;
        }
    }

    pub fn get(&self, target: Target) -> f32 {
        self.values[target as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hill_peaks_and_then_stays_home() {
        let lane = Lane { target: Target::PadCutoff, shape: Shape::Hill { start: 10.0, peak: 45.0, end: 80.0 }, depth: 2.0 };
        let mut e = Evolution::new(&[lane], &Rng::new(1));
        let mut at = |m: f64| {
            e.update(m * 60.0, 0.0);
            e.get(Target::PadCutoff)
        };
        assert_eq!([at(0.0), at(10.0), at(45.0), at(80.0), at(500.0)], [0.0, 0.0, 2.0, 0.0, 0.0]);
        assert!(at(30.0) > 0.5 && at(30.0) < 2.0);
    }
}
