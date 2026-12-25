//! The soundscapes, as constant data. Each value comes from the matching file in
//! `docs/soundscapes`.

pub use crate::evolution::{Lane, Shape, Target};

#[derive(Clone, Copy, Debug)]
pub struct Preset {
    pub id: &'static str,
    pub beds: &'static [Bed],
    pub pad: Option<Pad>,
    pub space: Space,
    pub evolution: &'static [Lane],
    /// Brings the preset to -23 LUFS. Measured with `renderer --check`.
    pub gain_db: f32,
}

/// A continuous noise layer.
#[derive(Clone, Copy, Debug)]
pub struct Bed {
    /// RMS level relative to the other layers.
    pub level_db: f32,
    /// Power-density slope in dB per octave.
    pub slope: f32,
    pub low_hz: f32,
    pub high_hz: f32,
    /// Correlation between left and right, from 0 (wide) to 1 (mono).
    pub correlation: f32,
    pub drift: Sway,
}

/// Slow random level movement of up to `depth_db` either way.
#[derive(Clone, Copy, Debug)]
pub struct Sway {
    pub depth_db: f32,
    pub seconds: (f32, f32),
}

impl Sway {
    pub const STILL: Self = Self { depth_db: 0.0, seconds: (60.0, 60.0) };
}

/// Sustained voices that follow a harmony.
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub level_db: f32,
    pub wave: Wave,
    pub harmony: Harmony,
    pub cutoff_hz: f32,
    /// Seconds for the first chord to fade in.
    pub enter: f32,
    /// Seconds for later notes to fade in and out.
    pub fade: f32,
    /// Seconds between one voice starting to change and the next.
    pub stagger: f32,
    pub sway: Sway,
    /// 0 is centred and 1 spreads the notes from left to right.
    pub spread: f32,
    /// A quiet fixed low sine: MIDI note and level relative to the pad.
    pub root: Option<(u8, f32)>,
}

#[derive(Clone, Copy, Debug)]
pub enum Wave {
    Triangle,
}

/// Chords are lists of MIDI notes, lowest first.
#[derive(Clone, Copy, Debug)]
pub enum Harmony {
    /// Move to any other chord after a random hold time in seconds.
    Walk { chords: &'static [&'static [u8]], hold: (f32, f32) },
}

/// Shared effects.
#[derive(Clone, Copy, Debug)]
pub struct Space {
    /// Reverb decay in seconds. 0 turns the reverb off.
    pub reverb: f32,
    pub damping_hz: f32,
    pub pad_send: f32,
}

impl Preset {
    pub fn by_id(id: &str) -> Option<&'static Preset> {
        PRESETS.iter().find(|p| p.id == id)
    }
}

pub static PRESETS: [Preset; 1] = [MIDNIGHT_KERNEL];

const MIDNIGHT_KERNEL: Preset = Preset {
    id: "midnight-kernel",
    beds: &[Bed {
        level_db: 0.0,
        slope: -4.5,
        low_hz: 110.0,
        high_hz: 5000.0,
        correlation: 0.4,
        drift: Sway { depth_db: 1.5, seconds: (25.0, 60.0) },
    }],
    pad: Some(Pad {
        level_db: -4.0,
        wave: Wave::Triangle,
        // D minor pentatonic with an E passing voicing. Neighbours share notes.
        harmony: Harmony::Walk { chords: &[&[50, 57, 62], &[53, 57, 60], &[50, 55, 62], &[52, 57, 62]], hold: (180.0, 300.0) },
        cutoff_hz: 700.0,
        enter: 90.0,
        fade: 20.0,
        stagger: 12.0,
        sway: Sway { depth_db: 2.0, seconds: (40.0, 90.0) },
        spread: 0.5,
        root: Some((38, -12.0)),
    }),
    space: Space { reverb: 6.0, damping_hz: 2500.0, pad_send: 0.5 },
    evolution: &[Lane { target: Target::BedTone, shape: Shape::Wander { every: (10.0, 18.0) }, depth: 2.0 }],
    gain_db: -27.6,
};
