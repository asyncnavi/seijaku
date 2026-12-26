//! The sixteen soundscapes. Values come from `docs/soundscapes`.

use crate::{
    evolution::{Lane, Shape as Move, Target},
    preset::{Bed, Drops, Harmony, Hold, Pad, Part, Preset, Score, Shape, Space, Sway, Timbre, Wave, Wind},
};

pub static PRESETS: [Preset; 16] = [
    MIDNIGHT_KERNEL,
    UNDERTOW,
    LONG_HORIZON,
    Preset { variations: &[TAPE_EVENING, TAPE_OPEN], ..TAPE_LOOM },
    STEADY_STATE,
    Preset { variations: &[IDLE_WOOD, IDLE_GLASS], ..IDLE_LOOP },
    COLD_AISLE,
    WATCHPOINT,
    QUIET_STACKS,
    Preset { variations: &[RAIN_ON_TILES, RAIN_ON_TIN], ..RAIN_ON_SLATE },
    PAPER_LANTERN,
    LONG_GRASS,
    Preset { variations: &[PROJECT_LATE, PROJECT_UP], ..SIDE_PROJECT },
    HOT_RELOAD,
    PAPER_PROTOTYPE,
    OPEN_CANVAS,
];

const EMPTY: Preset = Preset {
    id: "",
    beds: &[],
    wind: None,
    drops: &[],
    weather: Sway::STILL,
    hum: &[],
    harmony: Harmony::Fixed(&[]),
    pad: None,
    score: Score::None,
    space: Space::DRY,
    evolution: &[],
    gain_db: 0.0,
    shift: 0,
    variations: &[],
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

const UNDERTOW: Preset = Preset {
    id: "undertow",
    beds: &[
        Bed { level_db: 0.0, slope: -3.0, low_hz: 90.0, high_hz: 3500.0, correlation: 0.05, drift: sway(1.0, 20.0, 45.0) },
        Bed { level_db: -3.0, slope: -6.0, low_hz: 180.0, high_hz: 700.0, correlation: 0.4, drift: sway(3.0, 20.0, 45.0) },
    ],
    evolution: &[wander(Target::SecondBed, 10.0, 15.0, 2.0)],
    gain_db: -28.1,
    ..EMPTY
};

const LONG_HORIZON: Preset = Preset {
    id: "long-horizon",
    beds: &[Bed { level_db: -24.0, slope: -3.0, low_hz: 150.0, high_hz: 4000.0, correlation: 0.2, drift: Sway::STILL }],
    harmony: Harmony::OneVoice {
        start: &[50, 57, 62, 67],
        // G major.
        scale: &[50, 52, 54, 55, 57, 59, 60, 62, 64, 66, 67, 69, 71, 72, 74, 76],
        range: (50, 69),
        hold: (60.0, 120.0),
    },
    pad: Some(Pad {
        wave: Wave::Sines { partials: 6, falloff_db: 11.0 },
        cutoff_hz: 2500.0,
        fade: 15.0,
        rest: 5.0,
        sway: sway(1.0, 30.0, 80.0),
        spread: 0.3,
        ..Pad::BASE
    }),
    space: Space::hall(9.0, 3000.0, 0.45),
    evolution: &[Lane { target: Target::Register, shape: Move::Hill { start: 20.0, peak: 40.0, end: 75.0 }, depth: 5.0 }],
    gain_db: -24.6,
    ..EMPTY
};

/// B flat major seventh, F major seventh over A, D minor eleventh, C.
const EVENING_CHORDS: Harmony = Harmony::Loop {
    chords: &[&[46, 53, 57, 62, 65], &[45, 53, 57, 60, 64], &[50, 57, 60, 64, 67], &[48, 55, 62, 67]],
    substitutes: &[&[], &[45, 53, 60, 64, 67], &[50, 57, 62, 65], &[48, 58, 62, 65, 67]],
    chance: 0.2,
    hold: Hold::Seconds((32.0, 48.0)),
};
/// Fewer notes and wider gaps. C and G hold while the bass moves below them.
const OPEN_CHORDS: Harmony = Harmony::Loop {
    chords: &[&[45, 53, 60, 67], &[48, 55, 60, 67], &[50, 57, 60, 67], &[46, 53, 60, 67]],
    substitutes: &[&[], &[48, 55, 60, 64], &[50, 57, 60, 65], &[46, 53, 60, 65]],
    chance: 0.25,
    hold: Hold::Seconds((28.0, 44.0)),
};

const LOOM_PAD: Pad = Pad {
    wave: Wave::Saw { detune_cents: 8.0, second: 0.5 },
    cutoff_hz: 900.0,
    cutoff_octaves: 0.42,
    bloom: 1.3,
    drive: 0.45,
    cutoff_seconds: (30.0, 70.0),
    sway: sway(1.5, 25.0, 50.0),
    wow_cents: 3.0,
    wow_hz: 0.13,
    ..Pad::BASE
};

const TAPE_LOOM: Preset = Preset {
    id: "tape-loom",
    beds: &[Bed { level_db: -8.0, slope: -4.0, low_hz: 150.0, high_hz: 6000.0, correlation: 0.4, drift: sway(0.5, 30.0, 60.0) }],
    harmony: Harmony::Loop {
        // F major seventh, D minor eleventh, B flat major seventh, C ninth suspended.
        chords: &[&[45, 53, 60, 64, 67], &[50, 57, 60, 64, 67], &[46, 53, 57, 62, 65], &[48, 58, 62, 65, 67]],
        substitutes: &[&[], &[45, 53, 57, 60, 64], &[46, 53, 58, 62, 67], &[45, 55, 60, 64, 67]],
        chance: 0.2,
        hold: Hold::Seconds((32.0, 48.0)),
    },
    pad: Some(LOOM_PAD),
    space: Space { chorus: 0.3, ..Space::hall(5.0, 3500.0, 0.5) },
    evolution: &[Lane { target: Target::PadCutoff, shape: Move::Hill { start: 5.0, peak: 45.0, end: 85.0 }, depth: 0.35 }],
    gain_db: -23.0,
    ..EMPTY
};

/// Darker and slower, in another key.
const TAPE_EVENING: Preset = Preset {
    beds: &[Bed { level_db: -5.0, slope: -5.0, low_hz: 150.0, high_hz: 4000.0, correlation: 0.4, drift: sway(0.5, 30.0, 60.0) }],
    harmony: EVENING_CHORDS,
    shift: 2,
    pad: Some(Pad { cutoff_hz: 620.0, drive: 0.6, ..LOOM_PAD }),
    space: Space { chorus: 0.3, ..Space::hall(7.0, 2500.0, 0.6) },
    ..TAPE_LOOM
};
/// Clear, organ-like tones with less wear on them.
const TAPE_OPEN: Preset = Preset {
    beds: &[Bed { level_db: -14.0, slope: -3.5, low_hz: 200.0, high_hz: 6000.0, correlation: 0.4, drift: sway(0.5, 30.0, 60.0) }],
    harmony: OPEN_CHORDS,
    pad: Some(Pad { wave: Wave::Sines { partials: 6, falloff_db: 6.0 }, cutoff_hz: 2200.0, bloom: 0.8, drive: 0.2, ..LOOM_PAD }),
    ..TAPE_LOOM
};

// ---------------------------------------------------------------- Debugging

const STEADY_STATE: Preset = Preset {
    id: "steady-state",
    beds: &[Bed { level_db: 0.0, slope: -8.0, low_hz: 190.0, high_hz: 8000.0, correlation: 0.5, drift: Sway::STILL }],
    gain_db: -25.1,
    ..EMPTY
};

const IDLE_PAD: Pad = Pad {
    level_db: -9.0,
    wave: Wave::Sines { partials: 4, falloff_db: 10.0 },
    cutoff_hz: 1200.0,
    enter: 12.0,
    sway: sway(2.0, 25.0, 60.0),
    spread: 0.8,
    ..Pad::BASE
};

const IDLE_LOOP: Preset = Preset {
    id: "idle-loop",
    beds: &[Bed { level_db: 0.0, slope: -4.0, low_hz: 140.0, high_hz: 4000.0, correlation: 0.6, drift: sway(0.8, 30.0, 60.0) }],
    score: Score::Pulse {
        bpm: 50.0,
        note: 57,
        part: &Part {
            timbre: Timbre::Partials {
                // The second and third are 0.4 Hz apart and turn slowly as they ring.
                partials: &[
                    (0.5, -21.0, 1.1),
                    (1.0, 0.0, 1.5),
                    (1.002, -8.0, 1.7),
                    (2.0, -17.0, 0.8),
                    (3.0, -25.0, 0.5),
                    (4.03, -33.0, 0.25),
                ],
                attack: 0.09,
                cutoff_hz: 2000.0,
            },
            level_db: 12.0,
            pan: 0.0,
            reverb: 0.25,
            delay: 0.0,
            tremolo: false,
        },
    },
    // A very quiet open fifth, so that the pulse has something to rest on.
    harmony: Harmony::Fixed(&[57, 64, 69]),
    pad: Some(IDLE_PAD),
    space: Space { chorus: 0.25, ..Space::hall(3.5, 2500.0, 0.5) },
    evolution: &[wander(Target::NoteLevel, 10.0, 10.0, 1.5)],
    gain_db: -27.7,
    ..EMPTY
};

/// A dry wooden bar.
const IDLE_WOOD: Preset = Preset {
    score: Score::Pulse {
        bpm: 47.0,
        note: 62,
        part: &Part {
            timbre: Timbre::Partials {
                partials: &[(1.0, 0.0, 0.9), (2.0, -20.0, 0.5), (3.9, -13.0, 0.22), (9.2, -30.0, 0.08)],
                attack: 0.02,
                cutoff_hz: 2200.0,
            },
            level_db: 15.0,
            pan: 0.0,
            reverb: 0.15,
            delay: 0.0,
            tremolo: false,
        },
    },
    beds: &[Bed { level_db: 0.0, slope: -5.5, low_hz: 160.0, high_hz: 3000.0, correlation: 0.6, drift: sway(0.4, 30.0, 60.0) }],
    harmony: Harmony::Fixed(&[55, 62, 67]),
    gain_db: -27.6,
    ..IDLE_LOOP
};
/// A high glass bowl that rings into the next beat.
const IDLE_GLASS: Preset = Preset {
    score: Score::Pulse {
        bpm: 54.0,
        note: 69,
        part: &Part {
            timbre: Timbre::Partials {
                partials: &[(1.0, 0.0, 2.2), (1.0015, -7.0, 2.4), (2.76, -20.0, 1.1), (5.4, -34.0, 0.4)],
                attack: 0.05,
                cutoff_hz: 3500.0,
            },
            level_db: 8.0,
            pan: 0.0,
            reverb: 0.45,
            delay: 0.0,
            tremolo: false,
        },
    },
    beds: &[Bed { level_db: 0.0, slope: -4.0, low_hz: 180.0, high_hz: 4000.0, correlation: 0.4, drift: sway(0.8, 30.0, 60.0) }],
    harmony: Harmony::Fixed(&[57, 62, 69]),
    space: Space { chorus: 0.25, ..Space::hall(5.0, 4000.0, 0.5) },
    gain_db: -28.3,
    ..IDLE_LOOP
};

const COLD_AISLE: Preset = Preset {
    id: "cold-aisle",
    beds: &[
        Bed { level_db: 0.0, slope: -3.5, low_hz: 120.0, high_hz: 7000.0, correlation: 0.05, drift: sway(0.8, 40.0, 90.0) },
        Bed { level_db: -4.0, slope: -3.0, low_hz: 650.0, high_hz: 1100.0, correlation: 0.2, drift: sway(0.8, 40.0, 90.0) },
    ],
    hum: &[(55.0, -15.0), (110.0, -13.0), (165.0, -20.0)],
    evolution: &[wander(Target::SecondBed, 15.0, 15.0, 1.5)],
    gain_db: -28.4,
    ..EMPTY
};

const WATCHPOINT: Preset = Preset {
    id: "watchpoint",
    beds: &[Bed { level_db: -10.0, slope: -4.0, low_hz: 120.0, high_hz: 3000.0, correlation: 0.4, drift: Sway::STILL }],
    harmony: Harmony::Fixed(&[48, 55, 62, 67, 69]),
    pad: Some(Pad {
        wave: Wave::Sines { partials: 4, falloff_db: 9.0 },
        cutoff_hz: 1800.0,
        sway: sway(4.0, 25.0, 70.0),
        spread: 0.9,
        ..Pad::BASE
    }),
    space: Space::hall(5.0, 3000.0, 0.4),
    gain_db: -23.5,
    ..EMPTY
};

// ------------------------------------------------------------------ Reading

const QUIET_STACKS: Preset = Preset {
    id: "quiet-stacks",
    beds: &[Bed { level_db: 0.0, slope: -6.0, low_hz: 200.0, high_hz: 900.0, correlation: 0.92, drift: sway(0.7, 60.0, 120.0) }],
    gain_db: -25.1,
    ..EMPTY
};

const RAIN_ON_SLATE: Preset = Preset {
    id: "rain-on-slate",
    beds: &[
        Bed { level_db: -2.0, slope: -2.5, low_hz: 300.0, high_hz: 7000.0, correlation: 0.1, drift: Sway::STILL },
        Bed { level_db: -6.0, slope: -4.0, low_hz: 150.0, high_hz: 500.0, correlation: 0.5, drift: sway(0.5, 40.0, 90.0) },
    ],
    drops: &[
        Drops { level_db: -3.0, per_second: 260.0, ..Drops::FAR },
        // Near drops ring on the roof and scatter.
        Drops { level_db: -8.0, per_second: 18.0, hz: (420.0, 1500.0), range_db: 12.0, ring: 4.0, fall: 0.25, splash: 3 },
    ],
    weather: sway(1.2, 20.0, 60.0),
    space: Space { drop_send: 0.15, ..Space::hall(0.7, 5000.0, 0.0) },
    evolution: &[wander(Target::Density, 10.0, 20.0, 0.15)],
    gain_db: -27.3,
    ..EMPTY
};

/// Thick tiles in slow rain, heard from further inside.
const RAIN_ON_TILES: Preset = Preset {
    beds: &[
        Bed { level_db: -4.0, slope: -3.0, low_hz: 300.0, high_hz: 5000.0, correlation: 0.2, drift: Sway::STILL },
        Bed { level_db: -8.0, slope: -4.0, low_hz: 150.0, high_hz: 500.0, correlation: 0.5, drift: sway(0.5, 40.0, 90.0) },
    ],
    drops: &[
        Drops { level_db: -4.0, per_second: 150.0, hz: (800.0, 3400.0), ..Drops::FAR },
        Drops { level_db: -7.0, per_second: 14.0, hz: (330.0, 1100.0), range_db: 12.0, ring: 5.0, fall: 0.3, splash: 2 },
    ],
    gain_db: -26.0,
    ..RAIN_ON_SLATE
};
/// Thin metal in quick rain.
const RAIN_ON_TIN: Preset = Preset {
    beds: &[Bed { level_db: -4.0, slope: -2.5, low_hz: 400.0, high_hz: 6500.0, correlation: 0.1, drift: Sway::STILL }],
    drops: &[
        Drops { level_db: -3.0, per_second: 330.0, hz: (1300.0, 5200.0), ..Drops::FAR },
        Drops { level_db: -9.0, per_second: 30.0, hz: (700.0, 2100.0), range_db: 12.0, ring: 6.0, fall: 0.08, splash: 3 },
    ],
    gain_db: -25.4,
    ..RAIN_ON_SLATE
};

const PAPER_LANTERN: Preset = Preset {
    id: "paper-lantern",
    harmony: Harmony::Fixed(&[55, 62, 69, 71]),
    pad: Some(Pad {
        wave: Wave::Sines { partials: 3, falloff_db: 9.0 },
        cutoff_hz: 1500.0,
        sway: sway(2.0, 35.0, 80.0),
        together: true,
        spread: 0.3,
        ..Pad::BASE
    }),
    space: Space::hall(7.0, 2500.0, 0.5),
    evolution: &[Lane { target: Target::PadUpper, shape: Move::Ease { over: 60.0 }, depth: -3.0 }],
    gain_db: -22.4,
    ..EMPTY
};

const LONG_GRASS: Preset = Preset {
    id: "long-grass",
    beds: &[Bed { level_db: 0.0, slope: -4.0, low_hz: 120.0, high_hz: 5000.0, correlation: 0.3, drift: Sway::STILL }],
    wind: Some(Wind { level_db: -1.0, centre_hz: (380.0, 620.0), q: 1.2, depth_db: 2.5, seconds: (12.0, 35.0) }),
    evolution: &[Lane { target: Target::Calm, shape: Move::Ease { over: 30.0 }, depth: 0.5 }],
    gain_db: -28.5,
    ..EMPTY
};

// ---------------------------------------------------------- Creative Coding

/// Starts away from home: A flat, G minor, F minor, E flat, then C minor.
const LATE_CHORDS: Harmony = Harmony::Loop {
    chords: &[
        &[44, 55, 60, 63, 70],
        &[43, 58, 62, 65, 70],
        &[41, 56, 60, 63, 67],
        &[39, 55, 58, 62, 65],
        &[44, 55, 60, 63, 67],
        &[34, 56, 60, 62, 67],
        &[36, 55, 58, 62, 67],
        &[36, 55, 58, 63, 70],
    ],
    substitutes: &[
        &[],
        &[36, 55, 58, 63, 67],
        &[34, 56, 60, 63, 67],
        &[43, 55, 58, 62, 65],
        &[41, 56, 60, 63, 70],
        &[34, 56, 60, 63, 65],
        &[39, 55, 58, 62, 67],
        &[43, 58, 62, 65, 67],
    ],
    chance: 1.0 / 6.0,
    hold: Hold::Bars(1),
};

const KEYS: Part = Part {
    timbre: Timbre::Tine { attack: 0.004, decay: 3.2, bright: 1.3, mellow: 1.6, bell_db: -27.0, cutoff_hz: 2600.0 },
    level_db: -9.0,
    pan: 0.0,
    reverb: 0.3,
    delay: 0.0,
    tremolo: true,
};
const BASS: Part = Part {
    timbre: Timbre::Tine { attack: 0.01, decay: 1.5, bright: 0.5, mellow: 0.7, bell_db: -90.0, cutoff_hz: 450.0 },
    level_db: -5.0,
    pan: 0.0,
    reverb: 0.0,
    delay: 0.0,
    tremolo: false,
};
const KICK: Part =
    Part { timbre: Timbre::Kick { hz: 52.0, sweep: 1.6, decay: 0.3 }, level_db: -5.0, pan: 0.0, reverb: 0.0, delay: 0.0, tremolo: false };
const BRUSH: Part = Part {
    timbre: Timbre::Hit { centre_hz: 3200.0, q: 0.7, attack: 0.018, decay: 0.24 },
    level_db: -11.0,
    pan: 0.0,
    reverb: 0.15,
    delay: 0.0,
    tremolo: false,
};

const SIDE_PROJECT: Preset = Preset {
    id: "side-project",
    beds: &[Bed { level_db: -20.0, slope: -4.0, low_hz: 200.0, high_hz: 5000.0, correlation: 0.3, drift: Sway::STILL }],
    harmony: Harmony::Loop {
        // E flat major. The first note of each chord belongs to the bass.
        chords: &[
            &[39, 55, 58, 62, 65],
            &[36, 55, 58, 63, 70],
            &[44, 55, 60, 63, 70],
            &[34, 56, 60, 63, 67],
            &[43, 58, 62, 65, 70],
            &[36, 55, 58, 62, 67],
            &[41, 56, 60, 63, 67],
            &[34, 56, 60, 62, 65],
        ],
        substitutes: &[
            &[],
            &[43, 55, 58, 63, 70],
            &[41, 56, 60, 63, 67],
            &[34, 56, 61, 65, 68],
            &[39, 55, 58, 62, 65],
            &[44, 55, 60, 63, 67],
            &[44, 56, 60, 63, 67],
            &[40, 56, 58, 61, 67],
        ],
        chance: 1.0 / 6.0,
        hold: Hold::Bars(1),
    },
    score: Score::Groove { bpm: 74.0, keys: &KEYS, bass: &BASS, kick: &KICK, brush: &BRUSH, swing: 0.58, humanise: 0.012 },
    space: Space { tremolo_hz: 0.7, tremolo_db: 2.5, chorus: 0.5, ..Space::hall(2.4, 4000.0, 0.0) },
    evolution: &[Lane { target: Target::Drums, shape: Move::Dips { every: 15.0, length: 2.5 }, depth: -18.0 }],
    gain_db: -9.4,
    ..EMPTY
};

/// Slower and darker, with other chords.
const PROJECT_LATE: Preset = Preset {
    harmony: LATE_CHORDS,
    shift: 2,
    score: Score::Groove {
        bpm: 66.0,
        keys: &Part {
            timbre: Timbre::Tine { attack: 0.008, decay: 4.2, bright: 0.7, mellow: 2.0, bell_db: -40.0, cutoff_hz: 1500.0 },
            reverb: 0.45,
            ..KEYS
        },
        bass: &BASS,
        kick: &Part { level_db: -8.0, ..KICK },
        brush: &Part { level_db: -14.0, ..BRUSH },
        swing: 0.62,
        humanise: 0.016,
    },
    ..SIDE_PROJECT
};
/// Quicker, with soft vibraphone-like bars and no drums.
const PROJECT_UP: Preset = Preset {
    beds: &[Bed { level_db: -21.5, slope: -5.5, low_hz: 200.0, high_hz: 5000.0, correlation: 0.3, drift: Sway::STILL }],
    shift: -3,
    score: Score::Groove {
        bpm: 84.0,
        keys: &Part {
            timbre: Timbre::Partials {
                partials: &[(1.0, 0.0, 3.6), (4.0, -14.0, 1.0), (10.0, -32.0, 0.3)],
                attack: 0.006,
                cutoff_hz: 4200.0,
            },
            ..KEYS
        },
        bass: &Part { level_db: -9.0, ..BASS },
        kick: &Part { level_db: -90.0, ..KICK },
        brush: &Part { level_db: -90.0, ..BRUSH },
        swing: 0.54,
        humanise: 0.01,
    },
    gain_db: -7.9,
    ..SIDE_PROJECT
};

const HOT_RELOAD: Preset = Preset {
    id: "hot-reload",
    harmony: Harmony::Loop {
        // G mixolydian: G7, F, C, D minor. The last may turn major.
        chords: &[&[31, 55, 59, 62, 65], &[41, 57, 60, 65, 69], &[36, 55, 60, 64, 67], &[38, 57, 62, 65, 69]],
        substitutes: &[&[], &[33, 57, 60, 64, 67], &[40, 55, 59, 64, 67], &[38, 57, 62, 66, 69]],
        chance: 0.25,
        hold: Hold::Bars(4),
    },
    pad: Some(Pad {
        level_db: -13.0,
        wave: Wave::Saw { detune_cents: 10.0, second: 1.0 },
        skip_bass: true,
        cutoff_hz: 900.0,
        fade: 1.8,
        stagger: 0.0,
        sway: sway(1.0, 20.0, 40.0),
        spread: 0.8,
        ..Pad::BASE
    }),
    score: Score::Arp {
        bpm: 112.0,
        arp: &Part {
            timbre: Timbre::Filtered { shape: Shape::Saw, attack: 0.004, decay: 0.45, cutoff_hz: 1300.0, sweep_octaves: 1.6 },
            level_db: -9.0,
            pan: 0.0,
            reverb: 0.2,
            delay: 0.45,
            tremolo: false,
        },
        bass: &Part {
            timbre: Timbre::Filtered { shape: Shape::Square, attack: 0.006, decay: 0.5, cutoff_hz: 320.0, sweep_octaves: 0.8 },
            level_db: -10.0,
            pan: 0.0,
            reverb: 0.0,
            delay: 0.0,
            tremolo: false,
        },
        kick: &Part {
            timbre: Timbre::Kick { hz: 50.0, sweep: 2.0, decay: 0.28 },
            level_db: -3.0,
            pan: 0.0,
            reverb: 0.0,
            delay: 0.0,
            tremolo: false,
        },
        hat: &Part {
            timbre: Timbre::Hit { centre_hz: 7500.0, q: 1.0, attack: 0.002, decay: 0.07 },
            level_db: -15.0,
            pan: 0.0,
            reverb: 0.05,
            delay: 0.0,
            tremolo: false,
        },
    },
    // Three sixteenths at 112 BPM.
    space: Space { delay: 0.401_785_7, feedback: 0.4, ..Space::hall(2.0, 5000.0, 0.35) },
    evolution: &[
        wander(Target::NoteCutoff, 0.5, 1.0, 0.6),
        wander(Target::Density, 5.0, 7.0, 0.3),
        Lane { target: Target::Drums, shape: Move::Dips { every: 12.0, length: 2.0 }, depth: -15.0 },
    ],
    gain_db: -8.8,
    ..EMPTY
};

const MALLET: Timbre =
    Timbre::Partials { partials: &[(1.0, 0.0, 1.3), (3.9, -17.0, 0.45), (9.2, -30.0, 0.15)], attack: 0.004, cutoff_hz: 4000.0 };

const PAPER_PROTOTYPE: Preset = Preset {
    id: "paper-prototype",
    harmony: Harmony::Loop {
        // C, A minor, F major seventh, G.
        chords: &[&[48, 55, 60, 64], &[45, 57, 60, 64], &[48, 53, 57, 64], &[50, 55, 59, 62]],
        substitutes: &[&[], &[52, 59, 62, 67], &[50, 57, 60, 65], &[50, 55, 60, 67]],
        chance: 0.2,
        hold: Hold::Bars(8),
    },
    pad: Some(Pad {
        level_db: -14.0,
        wave: Wave::Sines { partials: 3, falloff_db: 10.0 },
        fade: 5.0,
        stagger: 0.5,
        sway: sway(1.0, 20.0, 50.0),
        ..Pad::BASE
    }),
    score: Score::Motifs {
        bpm: 92.0,
        a: &Part { timbre: MALLET, level_db: -4.0, pan: -0.45, reverb: 0.25, delay: 0.25, tremolo: false },
        b: &Part { timbre: MALLET, level_db: -5.0, pan: 0.45, reverb: 0.25, delay: 0.1, tremolo: false },
        // C major pentatonic.
        scale: &[48, 50, 52, 55, 57, 60, 62, 64, 67, 69, 72, 74, 76],
        density: 0.68,
    },
    // One beat at 92 BPM.
    space: Space { delay: 0.652_173_9, feedback: 0.3, ..Space::hall(3.0, 4500.0, 0.4) },
    evolution: &[wander(Target::Density, 10.0, 10.0, 0.25), wander(Target::NoteLevel, 0.35, 0.85, 1.0)],
    gain_db: -12.0,
    ..EMPTY
};

const OPEN_CANVAS: Preset = Preset {
    id: "open-canvas",
    beds: &[Bed { level_db: -20.0, slope: -3.0, low_hz: 300.0, high_hz: 6000.0, correlation: 0.1, drift: Sway::STILL }],
    harmony: Harmony::Walk {
        // D lydian: D major ninth, E over D, B minor over D.
        chords: &[&[50, 57, 61, 64, 66], &[50, 59, 64, 68, 71], &[50, 59, 62, 66, 69]],
        hold: (50.0, 80.0),
    },
    pad: Some(Pad {
        level_db: -4.0,
        wave: Wave::Sines { partials: 4, falloff_db: 8.0 },
        fade: 14.0,
        sway: sway(3.0, 25.0, 60.0),
        spread: 0.7,
        ..Pad::BASE
    }),
    score: Score::Bells {
        part: &Part {
            timbre: Timbre::Partials {
                partials: &[(1.0, 0.0, 4.5), (2.0, -12.0, 3.0), (3.01, -20.0, 1.8), (5.43, -28.0, 0.9)],
                attack: 0.03,
                cutoff_hz: 3500.0,
            },
            level_db: -3.0,
            pan: 0.0,
            reverb: 0.6,
            delay: 0.3,
            tremolo: false,
        },
        scale: &[62, 64, 66, 69, 71, 74, 76, 78, 81, 83, 86],
        per_minute: 14.0,
        min_gap: 0.8,
        max_gap: 12.0,
    },
    space: Space { delay: 0.75, feedback: 0.35, ..Space::hall(8.0, 5000.0, 0.5) },
    evolution: &[wander(Target::Density, 10.0, 15.0, 0.42), wander(Target::Register, 10.0, 15.0, 4.0)],
    gain_db: -19.9,
    ..EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use seijaku_dsp::mixer::note_hz;

    /// R7 forbids modulation from 8 to 40 Hz, and two held notes that are this
    /// close produce it by beating.
    #[test]
    fn held_notes_do_not_beat_at_8_to_40_hz() {
        for p in PRESETS.iter().filter(|p| p.pad.is_some()) {
            for number in 0..p.count() {
                let p = p.variation(number);
                let fixed;
                let (chords, more): (&[&[u8]], &[&[u8]]) = match p.harmony {
                    Harmony::Fixed(notes) | Harmony::OneVoice { start: notes, .. } => {
                        fixed = [notes];
                        (&fixed, &[])
                    }
                    Harmony::Walk { chords, .. } => (chords, &[]),
                    Harmony::Loop { chords, substitutes, .. } => (chords, substitutes),
                };
                let hz = |note: u8| note_hz(f32::from(note) + f32::from(p.shift));
                for chord in chords.iter().chain(more) {
                    for pair in chord.windows(2) {
                        let beat = hz(pair[1]) - hz(pair[0]);
                        assert!(beat >= 40.0, "{} {number}, moved by {}: {pair:?} beat at {beat:.0} Hz", p.id, p.shift);
                    }
                }
            }
        }
    }
}
