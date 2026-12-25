//! The types that describe a soundscape. The soundscapes are in `catalogue`.

pub use crate::catalogue::PRESETS;

use crate::evolution::Lane;

#[derive(Clone, Copy, Debug)]
pub struct Preset {
    pub id: &'static str,
    /// Up to three noise layers.
    pub beds: &'static [Bed],
    pub wind: Option<Wind>,
    pub drops: Option<Drops>,
    /// Up to three steady tones, as frequency and RMS level in dB.
    pub hum: &'static [(f32, f32)],
    pub harmony: Harmony,
    pub pad: Option<Pad>,
    pub score: Score,
    pub space: Space,
    /// Up to three lanes.
    pub evolution: &'static [Lane],
    /// Brings the preset to -23 LUFS. Measured with `renderer --check`.
    pub gain_db: f32,
}

impl Preset {
    pub fn by_id(id: &str) -> Option<&'static Preset> {
        PRESETS.iter().find(|p| p.id == id)
    }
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

/// Pink noise through a slowly moving band. Brighter is always louder.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub level_db: f32,
    pub centre_hz: (f32, f32),
    pub q: f32,
    pub depth_db: f32,
    pub seconds: (f32, f32),
}

/// A cloud of tiny decaying tones.
#[derive(Clone, Copy, Debug)]
pub struct Drops {
    pub level_db: f32,
    pub per_second: f32,
    pub hz: (f32, f32),
    /// The quietest drop, below the loudest.
    pub range_db: f32,
}

/// Chords are lists of MIDI notes, lowest first.
#[derive(Clone, Copy, Debug)]
pub enum Harmony {
    Fixed(&'static [u8]),
    /// Move to any other chord after a random hold time in seconds.
    Walk {
        chords: &'static [&'static [u8]],
        hold: (f32, f32),
    },
    /// Move one voice by one scale step at a time.
    OneVoice {
        start: &'static [u8],
        scale: &'static [u8],
        range: (u8, u8),
        hold: (f32, f32),
    },
    /// Repeat the chords in order. Each one after the first may be replaced by
    /// the substitute at the same position.
    Loop {
        chords: &'static [&'static [u8]],
        substitutes: &'static [&'static [u8]],
        chance: f32,
        hold: Hold,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum Hold {
    Seconds((f32, f32)),
    Bars(u64),
}

/// Sustained voices that follow the harmony.
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub level_db: f32,
    pub wave: Wave,
    /// Leave the lowest note of each chord to the bass.
    pub skip_bass: bool,
    pub cutoff_hz: f32,
    /// The cutoff wanders by up to this much either way.
    pub cutoff_octaves: f32,
    pub cutoff_seconds: (f32, f32),
    /// Seconds for the first chord to fade in.
    pub enter: f32,
    /// Seconds for later notes to fade in and out.
    pub fade: f32,
    /// Seconds between one voice starting to change and the next.
    pub stagger: f32,
    pub sway: Sway,
    /// Seconds that a new note waits for the old one to fade, so that
    /// neighbouring pitches do not beat.
    pub rest: f32,
    /// All notes swell together instead of one by one.
    pub together: bool,
    /// Slow pitch movement, the same in both ears.
    pub wow_cents: f32,
    pub wow_hz: f32,
    /// 0 is centred and 1 spreads the notes from left to right.
    pub spread: f32,
    /// A quiet fixed low sine: MIDI note and level relative to the pad.
    pub root: Option<(u8, f32)>,
}

impl Pad {
    pub const BASE: Self = Self {
        level_db: 0.0,
        wave: Wave::Triangle,
        skip_bass: false,
        cutoff_hz: 2000.0,
        cutoff_octaves: 0.0,
        cutoff_seconds: (30.0, 60.0),
        enter: 5.0,
        fade: 12.0,
        stagger: 3.0,
        rest: 0.0,
        sway: Sway::STILL,
        together: false,
        wow_cents: 0.0,
        wow_hz: 0.0,
        spread: 0.5,
        root: None,
    };
}

#[derive(Clone, Copy, Debug)]
pub enum Wave {
    Triangle,
    /// Two saws, detuned equally in both ears.
    Saw {
        detune_cents: f32,
    },
    /// Harmonic sines that fall by `falloff_db` per octave.
    Sines {
        partials: u32,
        falloff_db: f32,
    },
}

/// An instrument in a score.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub timbre: Timbre,
    pub level_db: f32,
    pub pan: f32,
    /// Send levels, from 0 to 1.
    pub reverb: f32,
    pub delay: f32,
    /// Follow the tremolo of the preset.
    pub tremolo: bool,
}

/// Every `decay` is the time in seconds to fall by 60 dB.
#[derive(Clone, Copy, Debug)]
pub enum Timbre {
    /// Up to four sines: frequency ratio, level in dB and decay.
    Partials { partials: &'static [(f32, f32, f32)], attack: f32, cutoff_hz: f32 },
    /// A bright wave through a low-pass filter that closes with the note.
    Filtered { shape: Shape, attack: f32, decay: f32, cutoff_hz: f32, sweep_octaves: f32 },
    /// A sine that starts `sweep` times higher and falls to `hz`.
    Kick { hz: f32, sweep: f32, decay: f32 },
    /// A short burst of band-passed noise.
    Hit { centre_hz: f32, q: f32, decay: f32 },
}

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Saw,
    Square,
}

/// What decides when notes happen. A soundscape has at most one.
#[derive(Clone, Copy, Debug)]
pub enum Score {
    None,
    /// The same note on every beat.
    Pulse {
        bpm: f32,
        part: &'static Part,
        note: u8,
    },
    /// Two-bar syncopated pattern. `swing` is 0.5 when straight, and
    /// `humanise` is the largest random delay in seconds.
    Groove {
        bpm: f32,
        keys: &'static Part,
        bass: &'static Part,
        kick: &'static Part,
        brush: &'static Part,
        swing: f32,
        humanise: f32,
    },
    /// Straight pulse with an arpeggio grouped in threes.
    Arp {
        bpm: f32,
        arp: &'static Part,
        bass: &'static Part,
        kick: &'static Part,
        hat: &'static Part,
    },
    /// A five-step motif against an eight-step one.
    Motifs {
        bpm: f32,
        a: &'static Part,
        b: &'static Part,
        scale: &'static [u8],
        density: f32,
    },
    /// Notes at random moments, at least `min_gap` and at most `max_gap` seconds apart.
    Bells {
        part: &'static Part,
        scale: &'static [u8],
        per_minute: f32,
        min_gap: f32,
        max_gap: f32,
    },
}

/// Shared effects.
#[derive(Clone, Copy, Debug)]
pub struct Space {
    /// Reverb decay in seconds. 0 turns the reverb off.
    pub reverb: f32,
    pub damping_hz: f32,
    pub pad_send: f32,
    /// Echo time in seconds. 0 turns the echo off.
    pub delay: f32,
    pub feedback: f32,
    /// Slow left-right movement of the parts that ask for it.
    pub tremolo_hz: f32,
    pub tremolo_db: f32,
}

impl Space {
    pub const DRY: Self =
        Self { reverb: 0.0, damping_hz: 4000.0, pad_send: 0.0, delay: 0.0, feedback: 0.0, tremolo_hz: 0.0, tremolo_db: 0.0 };

    pub const fn hall(reverb: f32, damping_hz: f32, pad_send: f32) -> Self {
        Self { reverb, damping_hz, pad_send, ..Self::DRY }
    }
}
