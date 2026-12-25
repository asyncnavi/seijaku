use crate::{
    BLOCK, Stereo,
    bed::BedLayer,
    composition::Progression,
    evolution::{Evolution, Target},
    pad::PadLayer,
    preset::Preset,
};
use dsp::{effects::Reverb, mixer::db, rng::Rng};

pub const MAX_BEDS: usize = 3;

/// One soundscape with all of its state. Effect memory is allocated once and
/// reused by every preset that this scene plays.
pub struct Scene {
    sample_rate: f32,
    preset: Option<&'static Preset>,
    beds: [Option<BedLayer>; MAX_BEDS],
    pad: Option<(Progression, PadLayer)>,
    reverb: Reverb,
    evolution: Evolution,
    samples: u64,
    split: f32,
}

impl Scene {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            preset: None,
            beds: [const { None }; MAX_BEDS],
            pad: None,
            reverb: Reverb::new(sample_rate),
            evolution: Evolution::new(&[], &Rng::new(0)),
            samples: 0,
            split: 1.0 - (-core::f32::consts::TAU * 600.0 / sample_rate).exp(),
        }
    }

    pub fn preset(&self) -> Option<&'static Preset> {
        self.preset
    }

    /// Start a preset from its beginning. Does not allocate.
    pub fn load(&mut self, preset: &'static Preset, seed: u64) {
        let (rate, rng) = (self.sample_rate, Rng::new(seed));
        self.preset = Some(preset);
        self.samples = 0;
        self.beds = core::array::from_fn(|i| preset.beds.get(i).map(|b| BedLayer::new(b, rate, &rng.fork(10 + i as u64))));
        self.pad = preset.pad.as_ref().map(|p| {
            let progression = Progression::new(p.harmony, rng.fork(20), rate / BLOCK as f32);
            let layer = PadLayer::new(p, progression.chord(), rate, rng.fork(21));
            (progression, layer)
        });
        self.evolution = Evolution::new(preset.evolution, &rng.fork(30));
        self.reverb.configure(preset.space.reverb, preset.space.damping_hz);
    }

    pub fn render(&mut self, out: &mut [Stereo; BLOCK]) {
        *out = [[0.0; 2]; BLOCK];
        let Some(preset) = self.preset else { return };
        let dt = BLOCK as f32 / self.sample_rate;
        self.evolution.update(self.samples as f64 / f64::from(self.sample_rate), dt);
        self.samples += BLOCK as u64;

        for bed in self.beds.iter_mut().flatten() {
            bed.render(out, dt, self.split, self.evolution.get(Target::BedTone));
        }
        let mut pad_out = [[0.0; 2]; BLOCK];
        if let Some((progression, layer)) = &mut self.pad {
            if progression.tick(1.0 / dt) {
                layer.change(progression.chord());
            }
            layer.render(&mut pad_out, dt, self.evolution.get(Target::PadCutoff));
        }
        let gain = db(preset.gain_db);
        let (send, wet_on) = (preset.space.pad_send, preset.space.reverb > 0.0);
        for (frame, pad) in out.iter_mut().zip(pad_out) {
            let wet = if wet_on { self.reverb.process(pad.map(|x| x * send)) } else { [0.0; 2] };
            for side in 0..2 {
                frame[side] = (frame[side] + pad[side] + wet[side]) * gain;
            }
        }
    }
}
