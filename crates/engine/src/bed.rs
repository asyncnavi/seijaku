use crate::{
    BLOCK, Stereo,
    preset::{Bed, Drops, Wind},
};
use seijaku_dsp::{
    filter::{BUTTERWORTH, Biquad, Svf},
    mixer::{db, pan},
    modulation::Drift,
    noise::TiltNoise,
    oscillator::Phase,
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

    pub fn render(&mut self, out: &mut [Stereo; BLOCK], dt: f32, split: f32, level_db: f32, tone_db: f32) {
        let target = db(self.spec.level_db + level_db + self.drift.next(dt) * self.spec.drift.depth_db);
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

/// Pink noise in a band whose centre, level and position follow slow curves.
#[derive(Clone, Debug)]
pub struct WindLayer {
    spec: Wind,
    noise: TiltNoise,
    filter: Svf,
    norm: f32,
    curve: Drift,
    place: Drift,
    gains: Stereo,
    sample_rate: f32,
}

impl WindLayer {
    pub fn new(spec: &Wind, sample_rate: f32, rng: &Rng) -> Self {
        let noise = TiltNoise::new(-3.0, sample_rate, rng.fork(1));
        let centre = (spec.centre_hz.0 * spec.centre_hz.1).sqrt();
        let norm = noise.unit_gain(&[Biquad::bandpass(centre, spec.q, sample_rate)], sample_rate);
        let (curve, place) = (Drift::new(spec.seconds, rng.fork(2)), Drift::new(spec.seconds, rng.fork(3)));
        Self { spec: *spec, noise, filter: Svf::default(), norm, curve, place, gains: [0.0; 2], sample_rate }
    }

    /// Returns where the layer is on its curve, from -1 to 1. `lead` is that
    /// place for the first layer.
    pub fn render(&mut self, out: &mut [Stereo; BLOCK], dt: f32, calm: f32, lead: f32) -> f32 {
        let x = if self.spec.follows { lead } else { self.curve.next(dt / (1.0 + calm.max(0.0))) };
        let (low, high) = self.spec.centre_hz;
        self.filter.set(low + (high - low) * (x + 1.0) / 2.0, self.spec.q, self.sample_rate);
        let level = db(self.spec.level_db + x * self.spec.depth_db) * self.norm * core::f32::consts::SQRT_2;
        let target = pan(self.place.next(dt) * 0.5).map(|g| g * level);
        let step = [0, 1].map(|i| (target[i] - self.gains[i]) / BLOCK as f32);
        for frame in out {
            let y = self.filter.process(self.noise.process()).band;
            for side in 0..2 {
                self.gains[side] += step[side];
                frame[side] += y * self.gains[side];
            }
        }
        x
    }
}

/// Steady low tones.
pub fn render_hum(out: &mut [Stereo; BLOCK], tones: &[(f32, f32)], phases: &mut [Phase], gain: f32, sample_rate: f32) {
    for (&(hz, level_db), phase) in tones.iter().zip(phases) {
        let (step, amplitude) = (Phase::step(hz, sample_rate), db(level_db) * core::f32::consts::SQRT_2 * gain);
        for frame in out.iter_mut() {
            let y = phase.sine() * amplitude;
            phase.advance(step);
            *frame = frame.map(|x| x + y);
        }
    }
}

const DROPS: usize = 48;
/// Drops may start on every eighth sample.
const GRID: usize = 8;

/// A dense cloud of tiny decaying sines, for rain.
#[derive(Clone, Debug)]
pub struct DropCloud {
    spec: Drops,
    rng: Rng,
    drops: [Drop; DROPS],
    drift: Drift,
    norm: f32,
    sample_rate: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Drop {
    phase: Phase,
    step: u32,
    gains: Stereo,
    level: f32,
    attack: f32,
    decay: f32,
    /// Samples before the drop starts.
    wait: u32,
    /// The step shrinks by this factor on every grid point.
    fall: f32,
}

impl DropCloud {
    pub fn new(spec: &Drops, sample_rate: f32, rng: &Rng) -> Self {
        // Mean energy of one drop is amplitude^2 * time constant / 4.
        let norm = db(spec.level_db) / (spec.per_second * spec.ring * 0.005 / 4.0).sqrt();
        Self {
            spec: *spec,
            rng: rng.fork(1),
            drops: [Drop::default(); DROPS],
            drift: Drift::new((40.0, 90.0), rng.fork(2)),
            norm,
            sample_rate,
        }
    }

    pub fn render(&mut self, out: &mut [Stereo; BLOCK], dt: f32, density: f32) {
        let rate = self.spec.per_second * (1.0 + density + self.drift.next(dt) * 0.12);
        let chance = rate * GRID as f32 / self.sample_rate;
        for part in out.as_chunks_mut::<GRID>().0 {
            if self.rng.chance(chance) {
                self.start();
            }
            for d in self.drops.iter_mut().filter(|d| d.level > 0.0) {
                if d.wait > 0 {
                    d.wait = d.wait.saturating_sub(GRID as u32);
                    continue;
                }
                for frame in part.iter_mut() {
                    d.attack = (d.attack + 0.04).min(1.0);
                    let y = d.phase.sine() * d.level * d.attack;
                    d.phase.advance(d.step);
                    d.level *= d.decay;
                    frame[0] += y * d.gains[0];
                    frame[1] += y * d.gains[1];
                }
                if d.fall < 1.0 {
                    d.step = (d.step as f32 * d.fall) as u32;
                }
                if d.level < self.norm * 1e-3 {
                    d.level = 0.0;
                }
            }
        }
    }

    fn start(&mut self) {
        let r = &mut self.rng;
        let (low, high) = self.spec.hz;
        let hz = low * (high / low).powf(r.unit());
        let level = db(-self.spec.range_db * r.unit()) * self.norm;
        let place = r.bipolar();
        self.add(hz, level, place, 0, 1.0);
        for _ in 0..self.spec.splash {
            let r = &mut self.rng;
            // The splash is higher, quieter and a little to the side.
            let (up, after) = (r.range((1.5, 3.5)), r.range((0.008, 0.06)));
            let (quieter, aside) = (db(-r.range((6.0, 14.0))), r.bipolar() * 0.2);
            self.add(hz * up, level * quieter, (place + aside).clamp(-1.0, 1.0), (after * self.sample_rate) as u32, 0.4);
        }
    }

    fn add(&mut self, hz: f32, level: f32, place: f32, wait: u32, ring: f32) {
        // Higher drops ring for less time: 3 to 7 ms.
        let seconds = (0.003 + 0.004 * self.spec.hz.0 / hz) * self.spec.ring * ring;
        if let Some(d) = self.drops.iter_mut().find(|d| d.level == 0.0) {
            let decay = (-1.0 / (seconds * self.sample_rate)).exp();
            let fall = (-self.spec.fall * GRID as f32 / (seconds * self.sample_rate)).exp2();
            let step = Phase::step(hz, self.sample_rate);
            *d = Drop { phase: Phase::default(), step, gains: pan(place), level, attack: 0.0, decay, wait, fall };
        }
    }
}
