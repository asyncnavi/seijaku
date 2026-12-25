use crate::{
    BLOCK, Stereo,
    bed::{BedLayer, DropCloud, WindLayer, render_hum},
    composition::Progression,
    evolution::{Evolution, Target},
    notes::{Buses, Notes},
    pad::{PadLayer, PadMoves},
    preset::{Harmony, Preset, Score},
    sequencer::Sequencer,
};
use seijaku_dsp::{
    effects::{Delay, Reverb},
    envelope::smoothstep,
    mixer::db,
    modulation::Lfo,
    oscillator::Phase,
    rng::Rng,
};

const MAX_BEDS: usize = 3;
const MAX_HUM: usize = 3;

/// One soundscape with all of its state. Effect memory is allocated once and
/// reused by every preset that this scene plays.
pub struct Scene {
    sample_rate: f32,
    preset: Option<&'static Preset>,
    seed: u64,
    beds: [Option<BedLayer>; MAX_BEDS],
    wind: Option<WindLayer>,
    drops: Option<DropCloud>,
    hum: [Phase; MAX_HUM],
    progression: Progression,
    pad: Option<PadLayer>,
    sequencer: Sequencer,
    notes: Notes,
    reverb: Reverb,
    delay: Delay,
    tremolo: Lfo,
    tremolo_gain: f32,
    evolution: Evolution,
    samples: u64,
    split: f32,
}

impl Scene {
    pub fn new(sample_rate: f32) -> Self {
        let rng = Rng::new(0);
        Self {
            sample_rate,
            preset: None,
            seed: 0,
            beds: [const { None }; MAX_BEDS],
            wind: None,
            drops: None,
            hum: Default::default(),
            progression: Progression::new(Harmony::Fixed(&[]), rng.clone(), 1.0),
            pad: None,
            sequencer: Sequencer::new(Score::None, sample_rate, rng.clone()),
            notes: Notes::new(sample_rate, rng.clone()),
            reverb: Reverb::new(sample_rate),
            delay: Delay::new(sample_rate),
            tremolo: Lfo::default(),
            tremolo_gain: 0.0,
            evolution: Evolution::new(&[], &rng),
            samples: 0,
            split: 1.0 - (-core::f32::consts::TAU * 600.0 / sample_rate).exp(),
        }
    }

    pub fn preset(&self) -> Option<&'static Preset> {
        self.preset
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Start a preset from its beginning. Does not allocate.
    pub fn load(&mut self, preset: &'static Preset, seed: u64) {
        let (rate, rng) = (self.sample_rate, Rng::new(seed));
        (self.preset, self.seed) = (Some(preset), seed);
        self.samples = 0;
        self.beds = core::array::from_fn(|i| preset.beds.get(i).map(|b| BedLayer::new(b, rate, &rng.fork(10 + i as u64))));
        self.wind = preset.wind.as_ref().map(|w| WindLayer::new(w, rate, &rng.fork(15)));
        self.drops = preset.drops.as_ref().map(|d| DropCloud::new(d, rate, &rng.fork(16)));
        self.hum = Default::default();
        self.progression = Progression::new(preset.harmony, rng.fork(20), rate / BLOCK as f32);
        self.pad = preset.pad.as_ref().map(|p| PadLayer::new(p, self.progression.chord(), rate, rng.fork(21)));
        self.sequencer = Sequencer::new(preset.score, rate, rng.fork(22));
        self.notes = Notes::new(rate, rng.fork(23));
        self.evolution = Evolution::new(preset.evolution, &rng.fork(30));
        self.reverb.configure(preset.space.reverb, preset.space.damping_hz);
        self.delay.configure(preset.space.delay, preset.space.feedback);
        self.tremolo = Lfo::new(preset.space.tremolo_hz, rate / BLOCK as f32);
        self.tremolo_gain = 0.0;
    }

    pub fn render(&mut self, out: &mut [Stereo; BLOCK]) {
        *out = [[0.0; 2]; BLOCK];
        let Some(preset) = self.preset else { return };
        let dt = BLOCK as f32 / self.sample_rate;
        let seconds = self.samples as f64 / f64::from(self.sample_rate);
        self.evolution.update(seconds, dt);
        self.samples += BLOCK as u64;

        self.render_steady(preset, out, dt, seconds);

        let bar = self.sequencer.tick();
        let changed = self.progression.tick(1.0 / dt, bar, self.evolution.get(Target::Register));
        let mut pad_out = [[0.0; 2]; BLOCK];
        if let Some(pad) = &mut self.pad {
            if changed {
                pad.change(self.progression.chord());
            }
            let moves = PadMoves { cutoff_octaves: self.evolution.get(Target::PadCutoff), upper_db: self.evolution.get(Target::PadUpper) };
            pad.render(&mut pad_out, dt, &moves);
        }

        let mut notes = Buses { dry: [[0.0; 2]; BLOCK], swaying: [[0.0; 2]; BLOCK], reverb: [[0.0; 2]; BLOCK], delay: [0.0; BLOCK] };
        self.sequencer.play(self.progression.chord(), &mut self.notes, &self.evolution, seconds);
        self.notes.render(&mut notes);
        self.mix(preset, out, &pad_out, &notes);
    }

    /// Everything that has no notes: noise, wind, rain and hum.
    fn render_steady(&mut self, preset: &Preset, out: &mut [Stereo; BLOCK], dt: f32, seconds: f64) {
        let tone = self.evolution.get(Target::BedTone);
        for (i, bed) in self.beds.iter_mut().flatten().enumerate() {
            let level = if i == 1 { self.evolution.get(Target::SecondBed) } else { 0.0 };
            bed.render(out, dt, self.split, level, tone);
        }
        if let Some(wind) = &mut self.wind {
            wind.render(out, dt, self.evolution.get(Target::Calm));
        }
        if let Some(drops) = &mut self.drops {
            drops.render(out, dt, self.evolution.get(Target::Density));
        }
        if !preset.hum.is_empty() {
            render_hum(out, preset.hum, &mut self.hum, smoothstep(seconds as f32 / 8.0), self.sample_rate);
        }
    }

    fn mix(&mut self, preset: &Preset, out: &mut [Stereo; BLOCK], pad: &[Stereo; BLOCK], notes: &Buses) {
        let space = &preset.space;
        let gain = db(preset.gain_db);
        // The two sides move in opposite directions, by `tremolo_db` in all.
        let before = self.tremolo_gain;
        self.tremolo_gain = self.tremolo.next() * (1.0 - db(-space.tremolo_db)) / 2.0;
        for (i, frame) in out.iter_mut().enumerate() {
            let sway = before + (self.tremolo_gain - before) * i as f32 / BLOCK as f32;
            let echo = if space.delay > 0.0 { self.delay.process(notes.delay[i]) } else { [0.0; 2] };
            let send = [0, 1].map(|s| pad[i][s] * space.pad_send + notes.reverb[i][s] + echo[s] * 0.25);
            let wet = if space.reverb > 0.0 { self.reverb.process(send) } else { [0.0; 2] };
            for side in 0..2 {
                let dry = notes.dry[i][side] + notes.swaying[i][side] * (1.0 + if side == 0 { sway } else { -sway });
                frame[side] = (frame[side] + pad[i][side] + dry + echo[side] + wet[side]) * gain;
            }
        }
    }
}
