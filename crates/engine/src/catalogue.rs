//! The soundscapes. Values come from `docs/soundscapes`.

use crate::{
    evolution::{Lane, Shape as Move, Target},
    preset::{Bed, Drops, Harmony, Hold, Pad, Part, Preset, Score, Shape, Space, Sway, Timbre, Wave, Wind},
};

pub static PRESETS: [Preset; 1] = [
    MIDNIGHT_KERNEL,
];

const EMPTY: Preset = Preset {
    id: "",
    beds: &[],
    wind: None,
    drops: None,
    hum: &[],
    harmony: Harmony::Fixed(&[]),
    pad: None,
    score: Score::None,
    space: Space::DRY,
    evolution: &[],
    gain_db: 0.0,
};

const fn sway(depth_db: f32, from: f32, to: f32) -> Sway {
    Sway { depth_db, seconds: (from, to) }
}

const fn wander(target: Target, from: f32, to: f32, depth: f32) -> Lane {
    Lane { target, shape: Move::Wander { every: (from, to) }, depth }
}

// ---------------------------------------------------------------- Deep Work

const MIDNIGHT_KERNEL: Preset = Preset {
    id: "midnight-kernel",
    beds: &[Bed { level_db: 0.0, slope: -4.5, low_hz: 110.0, high_hz: 5000.0, correlation: 0.4, drift: sway(1.5, 25.0, 60.0) }],
    // D minor pentatonic with an E as a passing tone. Neighbours share notes.
    harmony: Harmony::Walk { chords: &[&[50, 57, 62], &[53, 57, 60], &[50, 55, 62], &[52, 57, 62]], hold: (180.0, 300.0) },
    pad: Some(Pad {
        level_db: 0.0,
        cutoff_hz: 700.0,
        enter: 90.0,
        fade: 20.0,
        stagger: 12.0,
        sway: sway(2.0, 40.0, 90.0),
        root: Some((38, -12.0)),
        ..Pad::BASE
    }),
    space: Space::hall(6.0, 2500.0, 0.5),
    evolution: &[wander(Target::BedTone, 10.0, 18.0, 2.0)],
    gain_db: -28.4,
    ..EMPTY
};
