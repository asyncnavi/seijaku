use crate::{
    BLOCK, Stereo,
    composition::{Chord, MAX_NOTES},
    preset::{Pad, Wave},
};
use seijaku_dsp::{
    effects::saturate,
    envelope::{Adsr, AdsrSpec},
    filter::{BUTTERWORTH, Svf},
    mixer::{db, note_hz, pan},
    modulation::{Drift, Lfo},
    oscillator::Phase,
    rng::Rng,
};

/// Room for a full chord fading out while another fades in.
const SLOTS: usize = MAX_NOTES * 2;
pub const MAX_PARTIALS: usize = 6;

/// Slow offsets from the session evolution.
pub struct PadMoves {
    pub cutoff_octaves: f32,
    pub upper_db: f32,
}

#[derive(Clone, Debug)]
pub struct PadLayer {
    spec: Pad,
    slots: [Slot; SLOTS],
    filters: [Svf; 2],
    root: Phase,
    root_step: u32,
    root_gain: f32,
    norm: f32,
    entry: f32,
    cutoff_drift: Drift,
    shared_sway: Drift,
    wow: Lfo,
    rng: Rng,
    sample_rate: f32,
}

#[derive(Clone, Debug)]
struct Slot {
    note: u8,
    /// Seconds until the envelope starts, then seconds until it releases.
    wait: f32,
    leaving: bool,
    envelope: Adsr,
    /// The second phase is used only by the detuned saw.
    phases: [Phase; 2],
    steps: [u32; 2],
    sway: Drift,
    pan: Stereo,
    gain: f32,
    filter: Svf,
}

impl Slot {
    fn is_free(&self) -> bool {
        self.note == 0
    }
}

impl PadLayer {
    /// `shift` moves the root by semitones. The chord has already moved.
    pub fn new(spec: &Pad, chord: &Chord, shift: i8, sample_rate: f32, rng: Rng) -> Self {
        let slot = Slot {
            note: 0,
            wait: 0.0,
            leaving: false,
            envelope: Adsr::default(),
            phases: [Phase::default(); 2],
            steps: [0; 2],
            sway: Drift::new(spec.sway.seconds, rng.fork(0)),
            pan: [0.0; 2],
            gain: 0.0,
            filter: Svf::default(),
        };
        let power = match spec.wave {
            Wave::Triangle => 1.0 / 3.0,
            Wave::Saw { second, .. } => (1.0 + second * second) / 3.0,
            Wave::Sines { partials, falloff_db } => (1..=partials).map(|k| level_of(k, falloff_db).powi(2) / 2.0).sum(),
        };
        let voices = chord.notes().len().max(1) as f32;
        let mut layer = Self {
            spec: *spec,
            slots: core::array::from_fn(|_| slot.clone()),
            filters: Default::default(),
            root: Phase::default(),
            root_step: spec.root.map_or(0, |(note, _)| Phase::step(note_hz(f32::from(note) + f32::from(shift)), sample_rate)),
            root_gain: 0.0,
            norm: db(spec.level_db) / (voices * power).sqrt(),
            entry: 0.0,
            cutoff_drift: Drift::new(spec.cutoff_seconds, rng.fork(1001)),
            shared_sway: Drift::new(spec.sway.seconds, rng.fork(1002)),
            wow: Lfo::new(spec.wow_hz, sample_rate / BLOCK as f32),
            rng,
            sample_rate,
        };
        layer.play(chord, spec.enter, 0.0, 0.0);
        layer
    }

    /// Move to a new chord one voice at a time. Shared notes keep sounding.
    pub fn change(&mut self, chord: &Chord) {
        let mut order = 0.0;
        for s in &mut self.slots {
            if !s.is_free() && !s.leaving && !chord.notes().contains(&s.note) {
                (s.leaving, s.wait) = (true, order * self.spec.stagger);
                order += 1.0;
            }
        }
        self.play(chord, self.spec.fade, self.spec.stagger, self.spec.rest);
    }

    fn play(&mut self, chord: &Chord, attack: f32, stagger: f32, rest: f32) {
        let block_rate = self.sample_rate / BLOCK as f32;
        let detune = if let Wave::Saw { detune_cents, .. } = self.spec.wave { detune_cents } else { 0.0 };
        let mut order = 0.0;
        for (i, &note) in chord.notes().iter().enumerate().skip(usize::from(self.spec.skip_bass)) {
            if self.slots.iter().any(|s| s.note == note && !s.leaving) {
                continue;
            }
            let Some(slot) = self.slots.iter_mut().find(|s| s.is_free()) else { return };
            let place = if chord.notes().len() > 1 { i as f32 / (chord.notes().len() - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            // Neighbours take opposite sides.
            let side = if i % 2 == 0 { place } else { -place };
            let adsr = AdsrSpec { attack, decay: 0.0, sustain: 1.0, release: self.spec.fade };
            *slot = Slot {
                note,
                wait: rest + order * stagger,
                leaving: false,
                envelope: Adsr::start(&adsr, block_rate),
                phases: [(); 2].map(|()| Phase((self.rng.unit() * 4_294_967_040.0) as u32)),
                steps: [-0.5, 0.5].map(|side| Phase::step(note_hz(f32::from(note) + side * detune / 100.0), self.sample_rate)),
                sway: Drift::new(self.spec.sway.seconds, self.rng.fork(u64::from(note))),
                pan: pan(side * self.spec.spread),
                gain: 0.0,
                filter: Svf::default(),
            };
            order += 1.0;
        }
    }

    pub fn render(&mut self, out: &mut [Stereo; BLOCK], dt: f32, moves: &PadMoves) {
        *out = [[0.0; 2]; BLOCK];
        // One cent is a ratio of about 1.000578.
        let bend = 1.0 + self.wow.next() * self.spec.wow_cents * 0.000_577_8;
        let shared = self.shared_sway.next(dt);
        let cutoff = self.spec.cutoff_hz * (moves.cutoff_octaves + self.cutoff_drift.next(dt) * self.spec.cutoff_octaves).exp2();
        let mut levels = [0.0; MAX_PARTIALS];
        let mut partials = 0;
        if let Wave::Sines { partials: n, falloff_db } = self.spec.wave {
            partials = (n as usize).min(MAX_PARTIALS);
            for (k, level) in (1u32..).zip(&mut levels[..partials]) {
                *level = level_of(k, falloff_db) * if k > 1 { db(moves.upper_db) } else { 1.0 };
            }
        }
        for s in self.slots.iter_mut().filter(|s| !s.is_free()) {
            if s.wait > 0.0 {
                s.wait -= dt;
                if s.gain == 0.0 {
                    continue;
                }
            } else if s.leaving {
                s.envelope.release();
            }
            let level = s.envelope.next();
            if !s.envelope.is_active() {
                s.note = 0;
            }
            let sway = if self.spec.together { shared } else { s.sway.next(dt) };
            let target = level * db(sway * self.spec.sway.depth_db) * self.norm;
            let blooms = self.spec.bloom > 0.0;
            if blooms {
                s.filter.set(cutoff * ((level - 1.0 + sway * 0.5) * self.spec.bloom).exp2(), 0.6, self.sample_rate);
            }
            let steps = s.steps.map(|step| (step as f32 * bend) as u32);
            let slope = (target - s.gain) / BLOCK as f32;
            for frame in out.iter_mut() {
                s.gain += slope;
                let y = match self.spec.wave {
                    Wave::Triangle => s.phases[0].triangle(),
                    Wave::Saw { second, .. } => s.phases[0].saw(steps[0]) + s.phases[1].saw(steps[1]) * second,
                    Wave::Sines { .. } => (1u32..).zip(&levels[..partials]).map(|(k, level)| s.phases[0].harmonic(k) * level).sum(),
                };
                let y = if blooms { s.filter.process(y).low } else { y } * s.gain;
                s.phases[0].advance(steps[0]);
                s.phases[1].advance(steps[1]);
                frame[0] += y * s.pan[0];
                frame[1] += y * s.pan[1];
            }
            s.gain = target;
        }
        // With a filter for each note, the shared one only trims the top.
        let cutoff = if self.spec.bloom > 0.0 { cutoff * 3.0 } else { cutoff };
        self.filters.iter_mut().for_each(|f| f.set(cutoff, BUTTERWORTH, self.sample_rate));
        self.entry = (self.entry + dt / self.spec.enter.max(dt)).min(1.0);
        let root_target =
            self.spec.root.map_or(0.0, |(_, level)| db(self.spec.level_db + level) * seijaku_dsp::envelope::smoothstep(self.entry));
        let root_slope = (root_target - self.root_gain) / BLOCK as f32;
        let drive = self.spec.drive;
        for frame in out {
            self.root_gain += root_slope;
            let root = self.root.sine() * self.root_gain;
            self.root.advance(self.root_step);
            for (x, f) in frame.iter_mut().zip(&mut self.filters) {
                let y = f.process(*x).low;
                *x = if drive > 0.0 { saturate(y * drive) / drive } else { y } + root;
            }
        }
    }
}

/// Amplitude of partial `k` when levels fall by `falloff_db` per octave.
fn level_of(k: u32, falloff_db: f32) -> f32 {
    db(-falloff_db * (k as f32).log2())
}
