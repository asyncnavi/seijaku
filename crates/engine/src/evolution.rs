//! Slow change across a session.

use seijaku_dsp::{envelope::smoothstep, modulation::Drift, rng::Rng};

/// What a lane moves. The unit is given for each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// Bed level above 600 Hz, in dB.
    BedTone,
    /// Level of the second bed, in dB.
    SecondBed,
    /// Pad cutoff, in octaves.
    PadCutoff,
    /// Level of pad partials above the first, in dB.
    PadUpper,
    /// Register of the harmony, in semitones.
    Register,
    /// Cutoff of filtered notes, in octaves.
    NoteCutoff,
    /// Level of the main notes, in dB.
    NoteLevel,
    /// Event rate, as a fraction of the normal rate.
    Density,
    /// Level of the drums, in dB.
    Drums,
    /// Seconds added between wind movements, as a fraction of the normal time.
    Calm,
}

const TARGETS: usize = Target::Calm as usize + 1;

/// Times are in minutes from the start of the session.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// Smooth random movement that never stops.
    Wander { every: (f32, f32) },
    /// Rises to a peak, then returns and stays.
    Hill { start: f32, peak: f32, end: f32 },
    /// Moves once and stays.
    Ease { over: f32 },
    /// Moves away for `length` at the end of every period.
    Dips { every: f32, length: f32 },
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
            let every = if let Shape::Wander { every } = lane.shape { every } else { (1.0, 1.0) };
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
                Shape::Ease { over } => smoothstep(minutes / over),
                Shape::Dips { every, length } => {
                    // Fades take a quarter of the dip at each side.
                    let into = minutes % every - (every - length);
                    smoothstep(into / (length * 0.25)) - smoothstep((into - length * 0.75) / (length * 0.25))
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

    fn at(shape: Shape, minutes: &[f64]) -> Vec<f32> {
        let mut e = Evolution::new(&[Lane { target: Target::PadCutoff, shape, depth: 2.0 }], &Rng::new(1));
        let mut value = |m: &f64| {
            e.update(m * 60.0, 0.0);
            e.get(Target::PadCutoff)
        };
        minutes.iter().map(&mut value).collect()
    }

    #[test]
    fn shapes_do_what_the_architecture_says_after_90_minutes() {
        assert_eq!(at(Shape::Hill { start: 10.0, peak: 45.0, end: 80.0 }, &[0.0, 10.0, 45.0, 80.0, 500.0]), [0.0, 0.0, 2.0, 0.0, 0.0]);
        assert_eq!(at(Shape::Ease { over: 60.0 }, &[0.0, 60.0, 500.0]), [0.0, 2.0, 2.0]);
        assert_eq!(at(Shape::Dips { every: 15.0, length: 2.0 }, &[0.0, 12.9, 14.0, 15.0, 149.0]), [0.0, 0.0, 2.0, 0.0, 2.0]);
    }
}
