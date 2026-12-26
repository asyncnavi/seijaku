use crate::{BLOCK, Preset, Stereo, scene::Scene};
use seijaku_dsp::{effects::Limiter, mixer::Glide};

/// Seconds to cross from one soundscape to the next, and to finish a crossfade
/// when another choice is already waiting.
const CROSSFADE: f32 = 1.5;
const HURRY: f32 = 0.25;
/// The old soundscape has gone at `OLD_GONE` and the new one enters at
/// `NEW_ENTERS`, as parts of the crossfade. A short overlap keeps two rhythms
/// from playing together.
const OLD_GONE: f32 = 0.6;
const NEW_ENTERS: f32 = 0.3;
/// Seconds to fade in and out when playback starts and stops.
const FADE_IN: f32 = 1.5;
const FADE_OUT: f32 = 0.4;
/// About -1.5 dBFS, which leaves room for peaks between samples.
const CEILING: f32 = 0.84;

/// Owns every soundscape resource. All memory is allocated in [`AudioEngine::new`].
pub struct AudioEngine {
    sample_rate: f32,
    seed: u64,
    scenes: [Scene; 2],
    active: usize,
    /// 1 when the active scene has fully arrived.
    crossfade: Glide,
    waiting: Option<&'static Preset>,
    volume: Glide,
    transport: Glide,
    limiter: Limiter,
    block: [Stereo; BLOCK],
    used: usize,
}

impl AudioEngine {
    /// A sample rate outside 8 to 384 kHz falls back to 48 kHz.
    pub fn new(sample_rate: f32, seed: u64) -> Self {
        let sample_rate = if (8_000.0..=384_000.0).contains(&sample_rate) { sample_rate } else { 48_000.0 };
        Self {
            sample_rate,
            seed,
            scenes: [Scene::new(sample_rate), Scene::new(sample_rate)],
            active: 0,
            crossfade: Glide::new(1.0),
            waiting: None,
            volume: Glide::new(1.0),
            transport: Glide::new(1.0),
            limiter: Limiter::new(CEILING, sample_rate),
            block: [[0.0; 2]; BLOCK],
            used: BLOCK,
        }
    }

    fn blocks(&self, seconds: f32) -> f32 {
        seconds * self.sample_rate / BLOCK as f32
    }

    pub fn preset(&self) -> Option<&'static Preset> {
        self.scenes[self.active].preset()
    }

    /// Crossfade to a preset. A request during a crossfade speeds it up and
    /// waits, and the latest request wins. Loading the current preset changes nothing.
    /// Another variation of it continues the session at the same age.
    pub fn load_preset(&mut self, preset: &'static Preset) {
        let hurried = self.waiting.take().is_some();
        let current = &self.scenes[self.active];
        if current.preset().is_some_and(|p| core::ptr::eq(p, preset)) && current.seed() == self.seed {
            return;
        }
        let same = current.preset().is_some_and(|p| p.id == preset.id) && current.seed() == self.seed;
        let age = same.then(|| current.age());
        if current.preset().is_none() || self.is_paused() {
            self.start(preset, age);
            self.crossfade = Glide::new(1.0);
        } else if self.crossfade.is_settled() {
            self.active ^= 1;
            self.start(preset, age);
            self.crossfade = Glide::new(0.0);
            self.crossfade.to(1.0, self.blocks(CROSSFADE));
        } else {
            self.waiting = Some(preset);
            if !hurried {
                self.crossfade.to(1.0, self.blocks(HURRY));
            }
        }
    }

    fn start(&mut self, preset: &'static Preset, age: Option<u64>) {
        let scene = &mut self.scenes[self.active];
        match age {
            Some(age) => scene.join(preset, self.seed, age),
            None => scene.load(preset, self.seed),
        }
    }

    /// Crossfade to a new session of the current preset.
    pub fn reset(&mut self, seed: u64) {
        self.seed = seed;
        if let Some(preset) = self.waiting.or(self.preset()) {
            self.load_preset(preset);
        }
    }

    fn is_paused(&self) -> bool {
        self.transport.is_settled() && self.transport.value() == 0.0
    }

    /// Linear gain from 0 to 1. Other values are clamped, and NaN is ignored.
    pub fn set_volume(&mut self, volume: f32) {
        if !volume.is_nan() {
            self.volume.to(volume.clamp(0.0, 1.0), self.blocks(0.05));
        }
    }

    /// Fade in or out. Starts out playing.
    pub fn set_playing(&mut self, playing: bool) {
        let (target, seconds) = if playing { (1.0, FADE_IN) } else { (0.0, FADE_OUT) };
        self.transport.to(target, self.blocks(seconds));
    }

    /// Start silent, so that the first `set_playing(true)` fades in.
    pub fn silence(&mut self) {
        self.transport = Glide::new(0.0);
    }

    fn render_block(&mut self) {
        let before = self.volume.value() * self.transport.value();
        let after = self.volume.next() * self.transport.next();
        if self.is_paused() && before == 0.0 {
            // Paused: the composition waits here too.
            self.block = [[0.0; 2]; BLOCK];
            self.block.iter_mut().for_each(|f| *f = self.limiter.process(*f));
            return;
        }
        let x0 = self.crossfade.value();
        self.scenes[self.active].render(&mut self.block);
        if !self.crossfade.is_settled() {
            let x1 = self.crossfade.next();
            let mut old = [[0.0; 2]; BLOCK];
            self.scenes[self.active ^ 1].render(&mut old);
            for (i, (new, old)) in self.block.iter_mut().zip(old).enumerate() {
                let x = x0 + (x1 - x0) * i as f32 / BLOCK as f32;
                let quarter = core::f32::consts::FRAC_PI_2;
                let fall = ((x / OLD_GONE).min(1.0) * quarter).cos();
                let rise = (((x - NEW_ENTERS) / (1.0 - NEW_ENTERS)).max(0.0) * quarter).sin();
                *new = [new[0] * rise + old[0] * fall, new[1] * rise + old[1] * fall];
            }
        } else if let Some(next) = self.waiting.take() {
            self.load_preset(next);
        }
        for (i, frame) in self.block.iter_mut().enumerate() {
            let gain = before + (after - before) * i as f32 / BLOCK as f32;
            *frame = self.limiter.process(frame.map(|x| x * gain));
        }
    }

    /// Fill both channels. Any length works, and the shorter slice sets it.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            if self.used == BLOCK {
                self.render_block();
                self.used = 0;
            }
            [*l, *r] = self.block[self.used];
            self.used += 1;
        }
    }
}
