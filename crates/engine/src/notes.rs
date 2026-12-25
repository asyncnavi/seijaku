//! Short, decaying notes.

use crate::{
    BLOCK, Stereo,
    preset::{Part, Shape, Timbre},
};
use seijaku_dsp::{
    filter::Svf,
    mixer::{db, note_hz, pan},
    oscillator::Phase,
    rng::Rng,
};

const VOICES: usize = 32;
const PARTIALS: usize = 4;

/// Where notes are mixed: dry, dry with tremolo, and the two effect inputs.
pub struct Buses {
    pub dry: [Stereo; BLOCK],
    pub swaying: [Stereo; BLOCK],
    pub reverb: [Stereo; BLOCK],
    pub delay: [f32; BLOCK],
}

#[derive(Clone, Copy, Debug)]
pub struct NoteOn {
    pub part: &'static Part,
    /// Ignored by drums.
    pub note: u8,
    /// 0 to 1.
    pub velocity: f32,
    /// Added to the position of the part.
    pub pan: f32,
    /// Samples to wait before the note starts.
    pub wait: u32,
    /// Octaves added to the filter cutoff.
    pub cutoff: f32,
    pub gain_db: f32,
}

#[derive(Clone, Debug)]
struct Voice {
    part: &'static Part,
    wait: u32,
    age: u32,
    length: u32,
    attack: f32,
    phases: [Phase; PARTIALS],
    steps: [u32; PARTIALS],
    levels: [f32; PARTIALS],
    decays: [f32; PARTIALS],
    sweep: f32,
    filter: Svf,
    cutoff: f32,
    gains: Stereo,
}

pub struct Notes {
    voices: [Option<Voice>; VOICES],
    rng: Rng,
    sample_rate: f32,
}

impl Notes {
    pub fn new(sample_rate: f32, rng: Rng) -> Self {
        Self { voices: [const { None }; VOICES], rng, sample_rate }
    }

    pub fn play(&mut self, on: NoteOn) {
        let rate = self.sample_rate;
        // `seconds` is the time to fall by 60 dB.
        let decay = |seconds: f32| (-6.908 / (seconds * rate)).exp();
        let mut v = Voice {
            part: on.part,
            wait: on.wait,
            age: 0,
            length: 0,
            attack: 1.0,
            phases: [Phase::default(); PARTIALS],
            steps: [0; PARTIALS],
            levels: [0.0; PARTIALS],
            decays: [0.0; PARTIALS],
            sweep: 0.0,
            filter: Svf::default(),
            cutoff: 0.0,
            gains: [0.0; 2],
        };
        let level = db(on.part.level_db + on.gain_db) * on.velocity;
        v.gains = pan(on.part.pan + on.pan).map(|g| g * level);
        let hz = note_hz(on.note.into());
        let (attack, longest) = match on.part.timbre {
            Timbre::Partials { partials, attack, cutoff_hz } => {
                for (i, &(ratio, level_db, seconds)) in partials.iter().take(PARTIALS).enumerate() {
                    // Filtering a sine only changes its level.
                    let filtered = 1.0 / (1.0 + (hz * ratio / cutoff_hz).powi(4)).sqrt();
                    v.steps[i] = Phase::step(hz * ratio, rate);
                    v.levels[i] = db(level_db) * filtered;
                    v.decays[i] = decay(seconds);
                }
                (attack, partials.iter().fold(0.0, |m: f32, p| m.max(p.2)))
            }
            Timbre::Filtered { attack, decay: seconds, cutoff_hz, .. } => {
                v.steps[0] = Phase::step(hz, rate);
                (v.levels[0], v.decays[0]) = (1.0, decay(seconds));
                v.cutoff = cutoff_hz * on.cutoff.exp2();
                (attack, seconds)
            }
            Timbre::Kick { hz, decay: seconds, .. } => {
                v.steps[0] = Phase::step(hz, rate);
                (v.levels[0], v.decays[0]) = (1.0, decay(seconds));
                v.sweep = 1.0;
                (0.004, seconds)
            }
            Timbre::Hit { centre_hz, q, decay: seconds } => {
                (v.levels[0], v.decays[0]) = (1.0, decay(seconds));
                v.filter.set(centre_hz, q, rate);
                (0.002, seconds)
            }
        };
        v.attack = 1.0 / (attack * rate).max(1.0);
        v.length = ((attack + longest * 1.2) * rate) as u32;
        // With no free voice, replace the oldest: it has decayed the most.
        let slot = self.voices.iter().position(Option::is_none).or_else(|| {
            let age = |v: &Option<Voice>| v.as_ref().map_or(0.0, |v| v.age as f32 / v.length.max(1) as f32);
            (0..VOICES).max_by(|a, b| age(&self.voices[*a]).total_cmp(&age(&self.voices[*b])))
        });
        if let Some(i) = slot {
            self.voices[i] = Some(v);
        }
    }

    pub fn render(&mut self, out: &mut Buses) {
        for slot in &mut self.voices {
            let Some(v) = slot else { continue };
            if v.wait >= BLOCK as u32 {
                v.wait -= BLOCK as u32;
                continue;
            }
            let from = core::mem::take(&mut v.wait) as usize;
            if let Timbre::Filtered { sweep_octaves, .. } = v.part.timbre {
                // The filter closes with the note, by up to `sweep_octaves`.
                v.filter.set(v.cutoff * ((v.levels[0] - 1.0) * sweep_octaves).exp2(), 0.9, self.sample_rate);
            }
            let dry = if v.part.tremolo { &mut out.swaying } else { &mut out.dry };
            for i in from..BLOCK {
                let mut y = 0.0;
                match v.part.timbre {
                    Timbre::Partials { partials, .. } => {
                        for p in 0..partials.len().min(PARTIALS) {
                            y += v.phases[p].sine() * v.levels[p];
                            v.phases[p].advance(v.steps[p]);
                            v.levels[p] *= v.decays[p];
                        }
                    }
                    Timbre::Filtered { shape, .. } => {
                        let x = match shape {
                            Shape::Saw => v.phases[0].saw(v.steps[0]),
                            Shape::Square => v.phases[0].square(v.steps[0]),
                        };
                        y = v.filter.process(x).low * v.levels[0];
                        v.phases[0].advance(v.steps[0]);
                        v.levels[0] *= v.decays[0];
                    }
                    Timbre::Kick { sweep, .. } => {
                        y = v.phases[0].sine() * v.levels[0];
                        v.phases[0].advance((v.steps[0] as f32 * (1.0 + sweep * v.sweep)) as u32);
                        v.sweep *= 1.0 - 60.0 / self.sample_rate;
                        v.levels[0] *= v.decays[0];
                    }
                    Timbre::Hit { .. } => {
                        y = v.filter.process(self.rng.bipolar()).band * v.levels[0];
                        v.levels[0] *= v.decays[0];
                    }
                }
                let rise = (v.age as f32 * v.attack).min(1.0);
                y *= rise * rise * (3.0 - 2.0 * rise);
                v.age += 1;
                let stereo = v.gains.map(|g| g * y);
                for side in 0..2 {
                    dry[i][side] += stereo[side];
                    out.reverb[i][side] += stereo[side] * v.part.reverb;
                }
                out.delay[i] += (stereo[0] + stereo[1]) * 0.5 * v.part.delay;
            }
            if v.age >= v.length {
                *slot = None;
            }
        }
    }
}
