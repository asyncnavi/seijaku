use crate::{
    BLOCK, Stereo,
    bed::{BedLayer, DropCloud, WindLayer, render_hum},
    composition::Progression,
    evolution::{Evolution, Target},
    notes::{Buses, Notes},
    pad::{PadLayer, PadMoves},
    preset::{Harmony, Preset, Score, Sway},
    sequencer::Sequencer,
};
use seijaku_dsp::{
    effects::{Chorus, Delay, Reverb},
    envelope::smoothstep,
    mixer::db,
    modulation::{Drift, Lfo},
    oscillator::Phase,
    rng::Rng,
};

const MAX_BEDS: usize = 3;
const MAX_WINDS: usize = 3;
const MAX_HUM: usize = 3;
const MAX_DROPS: usize = 2;
/// Seconds after which every layer of every preset has entered.
const SETTLED: f32 = 240.0;

/// One soundscape with all of its state. Effect memory is allocated once and
/// reused by every preset that this scene plays.
pub struct Scene {
    sample_rate: f32,
    preset: Option<&'static Preset>,
    seed: u64,
    beds: [Option<BedLayer>; MAX_BEDS],
    winds: [Option<WindLayer>; MAX_WINDS],
    drops: [Option<DropCloud>; MAX_DROPS],
    weather: Drift,
    chorus: Chorus,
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
            winds: [const { None }; MAX_WINDS],
            drops: [const { None }; MAX_DROPS],
            weather: Drift::new(Sway::STILL.seconds, rng.clone()),
            chorus: Chorus::new(sample_rate),
            hum: Default::default(),
            progression: Progression::new(Harmony::Fixed(&[]), 0, rng.clone(), 1.0),
            pad: None,
            sequencer: Sequencer::new(Score::None, 0, sample_rate, rng.clone()),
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

    /// Samples since the session began.
    pub fn age(&self) -> u64 {
        self.samples
    }

    /// Start a preset from its beginning. Does not allocate.
    pub fn load(&mut self, preset: &'static Preset, seed: u64) {
        self.begin(preset, seed, 0);
    }

    /// Start a preset in the middle of a session, with every layer present.
    pub fn join(&mut self, preset: &'static Preset, seed: u64, age: u64) {
        self.begin(preset, seed, age.max((SETTLED * self.sample_rate) as u64));
    }

    fn begin(&mut self, preset: &'static Preset, seed: u64, age: u64) {
        let (rate, rng) = (self.sample_rate, Rng::new(seed));
        (self.preset, self.seed) = (Some(preset), seed);
        self.samples = age;
        self.beds = core::array::from_fn(|i| preset.beds.get(i).map(|b| BedLayer::new(b, rate, &rng.fork(10 + i as u64))));
        self.winds = core::array::from_fn(|i| preset.wind.get(i).map(|w| WindLayer::new(w, rate, &rng.fork(50 + i as u64))));
        self.drops = core::array::from_fn(|i| preset.drops.get(i).map(|d| DropCloud::new(d, rate, &rng.fork(16 + i as u64))));
        self.weather = Drift::new(preset.weather.seconds, rng.fork(18));
        self.chorus.clear();
        self.hum = Default::default();
        self.progression = Progression::new(preset.harmony, preset.shift, rng.fork(20), rate / BLOCK as f32);
        self.pad = preset.pad.map(|mut p| {
            if age > 0 {
                p.enter = p.enter.min(1.0);
            }
            PadLayer::new(&p, self.progression.chord(), preset.shift, rate, rng.fork(21))
        });
        self.sequencer = Sequencer::new(preset.score, preset.shift, rate, rng.fork(22));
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

        let mut drops = [[0.0; 2]; BLOCK];
        self.render_steady(preset, out, &mut drops, dt, seconds);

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
        self.mix(preset, out, &drops, &mut pad_out, &mut notes);
    }

    /// Everything that has no notes: noise, wind, rain and hum.
    fn render_steady(&mut self, preset: &Preset, out: &mut [Stereo; BLOCK], rain: &mut [Stereo; BLOCK], dt: f32, seconds: f64) {
        // Every layer of rain follows the same curve, as in real weather.
        let weather = self.weather.next(dt) * preset.weather.depth_db;
        let tone = self.evolution.get(Target::BedTone);
        for (i, bed) in self.beds.iter_mut().flatten().enumerate() {
            let level = if i == 1 { self.evolution.get(Target::SecondBed) } else { 0.0 };
            bed.render(out, dt, self.split, level + weather, tone);
        }
        let mut lead = 0.0;
        for (i, wind) in self.winds.iter_mut().flatten().enumerate() {
            let x = wind.render(out, dt, self.evolution.get(Target::Calm), lead);
            if i == 0 {
                lead = x;
            }
        }
        for drops in self.drops.iter_mut().flatten() {
            drops.render(rain, dt, self.evolution.get(Target::Density) + weather * 0.12);
        }
        if !preset.hum.is_empty() {
            render_hum(out, preset.hum, &mut self.hum, smoothstep(seconds as f32 / 8.0), self.sample_rate);
        }
    }

    fn mix(&mut self, preset: &Preset, out: &mut [Stereo; BLOCK], rain: &[Stereo; BLOCK], pad: &mut [Stereo; BLOCK], notes: &mut Buses) {
        let space = &preset.space;
        let gain = db(preset.gain_db);
        if space.chorus > 0.0 {
            let bus = if preset.pad.is_some() { &mut *pad } else { &mut notes.swaying };
            for frame in bus.iter_mut() {
                *frame = self.chorus.process(*frame, space.chorus);
            }
        }
        // The two sides move in opposite directions, by `tremolo_db` in all.
        let before = self.tremolo_gain;
        self.tremolo_gain = self.tremolo.next() * (1.0 - db(-space.tremolo_db)) / 2.0;
        for (i, frame) in out.iter_mut().enumerate() {
            let sway = before + (self.tremolo_gain - before) * i as f32 / BLOCK as f32;
            let echo = if space.delay > 0.0 { self.delay.process(notes.delay[i]) } else { [0.0; 2] };
            let send = [0, 1].map(|s| pad[i][s] * space.pad_send + rain[i][s] * space.drop_send + notes.reverb[i][s] + echo[s] * 0.25);
            let wet = if space.reverb > 0.0 { self.reverb.process(send) } else { [0.0; 2] };
            for side in 0..2 {
                let dry = notes.dry[i][side] + notes.swaying[i][side] * (1.0 + if side == 0 { sway } else { -sway });
                frame[side] = (frame[side] + rain[i][side] + pad[i][side] + dry + echo[side] + wet[side]) * gain;
            }
        }
    }
}
