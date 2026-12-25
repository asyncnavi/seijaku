use crate::{BLOCK, Stereo, preset::Bed};
use dsp::{
    filter::{BUTTERWORTH, Biquad},
    mixer::db,
    modulation::Drift,
    noise::TiltNoise,
    rng::Rng,
};

/// Two independent noise channels, mixed to reach the requested correlation.
#[derive(Clone, Debug)]
pub struct BedLayer {
    spec: Bed,
    channels: [Channel; 2],
    matrix: [f32; 2],
    drift: Drift,
    gain: f32,
}

#[derive(Clone, Debug)]
struct Channel {
    noise: TiltNoise,
    filters: [Biquad; 2],
    norm: f32,
    /// One-pole split at 600 Hz, used to change the tone over a session.
    low: f32,
}

impl BedLayer {
    pub fn new(spec: &Bed, sample_rate: f32, rng: &Rng) -> Self {
        let filters = [Biquad::highpass(spec.low_hz, BUTTERWORTH, sample_rate), Biquad::lowpass(spec.high_hz, BUTTERWORTH, sample_rate)];
        let channels = [1, 2].map(|stream| {
            let noise = TiltNoise::new(spec.slope, sample_rate, rng.fork(stream));
            let norm = noise.unit_gain(&filters, sample_rate);
            Channel { noise, filters, norm, low: 0.0 }
        });
        let c = spec.correlation.clamp(0.0, 1.0);
        Self {
            spec: *spec,
            channels,
            matrix: [((1.0 + c) / 2.0).sqrt(), ((1.0 - c) / 2.0).sqrt()],
            drift: Drift::new(spec.drift.seconds, rng.fork(3)),
            gain: 0.0,
        }
    }

    pub fn render(&mut self, out: &mut [Stereo; BLOCK], dt: f32, split: f32, tone_db: f32) {
        let target = db(self.spec.level_db + self.drift.next(dt) * self.spec.drift.depth_db);
        let step = (target - self.gain) / BLOCK as f32;
        let high = db(tone_db);
        for frame in out {
            self.gain += step;
            let [mid, side] = self.channels.each_mut().map(|c| {
                let x = c.filters.iter_mut().fold(c.noise.process() * c.norm, |x, f| f.process(x));
                c.low += (x - c.low) * split;
                c.low + (x - c.low) * high
            });
            let (m, s) = (mid * self.matrix[0] * self.gain, side * self.matrix[1] * self.gain);
            frame[0] += m + s;
            frame[1] += m - s;
        }
    }
}
