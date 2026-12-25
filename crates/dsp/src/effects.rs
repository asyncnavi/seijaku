use crate::{flush, oscillator::Phase};

const LINES: usize = 8;
/// Mutually prime lengths near 30 to 60 ms at 48 kHz, so echoes do not line up.
const LENGTHS: [usize; LINES] = [1433, 1601, 1867, 2053, 2251, 2399, 2617, 2797];
const DIFFUSERS: [[usize; 3]; 2] = [[142, 379, 601], [151, 397, 577]];

#[derive(Clone, Debug)]
struct Line {
    buffer: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(samples: usize) -> Self {
        Self { buffer: vec![0.0; samples.max(1)], at: 0 }
    }

    #[inline]
    fn read(&self) -> f32 {
        self.buffer[self.at]
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.buffer[self.at] = flush(x);
        self.at += 1;
        if self.at == self.buffer.len() {
            self.at = 0;
        }
    }

    fn clear(&mut self) {
        self.buffer.fill(0.0);
    }
}

/// Feedback delay network: diffusers, then eight lines mixed by a Householder
/// matrix, which loses no energy. All decay comes from the per-line gains and
/// the damping filters.
#[derive(Clone, Debug)]
pub struct Reverb {
    lines: [Line; LINES],
    diffusers: [[Line; 3]; 2],
    damp: [f32; LINES],
    gains: [f32; LINES],
    damping: f32,
    level: f32,
    sample_rate: f32,
}

impl Reverb {
    pub fn new(sample_rate: f32) -> Self {
        let scaled = |n: usize| (n as f32 * sample_rate / 48_000.0) as usize;
        let mut r = Self {
            lines: LENGTHS.map(|n| Line::new(scaled(n))),
            diffusers: DIFFUSERS.map(|d| d.map(|n| Line::new(scaled(n)))),
            damp: [0.0; LINES],
            gains: [0.0; LINES],
            damping: 0.0,
            level: 0.0,
            sample_rate,
        };
        r.configure(1.0, 4000.0);
        r
    }

    /// `seconds` is the time to fall by 60 dB. `damping_hz` is where highs start
    /// to decay faster. Clears the tail.
    pub fn configure(&mut self, seconds: f32, damping_hz: f32) {
        let seconds = if seconds.is_finite() { seconds.clamp(0.1, 20.0) } else { 1.0 };
        for (gain, line) in self.gains.iter_mut().zip(&self.lines) {
            *gain = 10f32.powf(-3.0 * line.buffer.len() as f32 / (seconds * self.sample_rate));
        }
        let mean = self.gains.iter().sum::<f32>() / LINES as f32;
        // Keeps the wet level roughly equal for every decay time.
        self.level = (1.0 - mean * mean).sqrt();
        self.damping = (-core::f32::consts::TAU * crate::safe_cutoff(damping_hz, self.sample_rate) / self.sample_rate).exp();
        self.damp = [0.0; LINES];
        self.lines.iter_mut().chain(self.diffusers.iter_mut().flatten()).for_each(Line::clear);
    }

    #[inline]
    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        let mut wide = input;
        for (x, row) in wide.iter_mut().zip(&mut self.diffusers) {
            for d in row {
                let delayed = d.read();
                let v = *x - 0.6 * delayed;
                d.write(v);
                *x = delayed + 0.6 * v;
            }
        }
        let mut y = [0.0; LINES];
        for (i, y) in y.iter_mut().enumerate() {
            let x = self.lines[i].read() * self.gains[i];
            self.damp[i] = flush(x + (self.damp[i] - x) * self.damping);
            *y = self.damp[i];
        }
        let feedback = y.iter().sum::<f32>() * (2.0 / LINES as f32);
        let mut out = [0.0; 2];
        for (i, y) in y.into_iter().enumerate() {
            let side = i & 1;
            let sign = if i & 2 == 0 { 1.0 } else { -1.0 };
            self.lines[i].write(wide[side] * sign + y - feedback);
            out[side] += y * sign;
        }
        out.map(|x| x * self.level * 0.5)
    }
}

/// Slow stereo chorus. Each side adds a copy whose delay moves the other way.
///
/// The copies move by about two cents, so the ears never get a steady
/// difference in pitch.
#[derive(Clone, Debug)]
pub struct Chorus {
    buffer: Vec<f32>,
    at: usize,
    lfo: Phase,
    step: u32,
    sample_rate: f32,
}

impl Chorus {
    const CENTRE: f32 = 0.007;
    const DEPTH: f32 = 0.0008;
    const HZ: f32 = 0.23;

    pub fn new(sample_rate: f32) -> Self {
        let size = ((Self::CENTRE + Self::DEPTH) * sample_rate) as usize + 3;
        Self { buffer: vec![0.0; size], at: 0, lfo: Phase::default(), step: Phase::step(Self::HZ, sample_rate), sample_rate }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.lfo = Phase::default();
    }

    /// `mix` is the level of the copies, from 0 to 1. Total power stays equal.
    #[inline]
    pub fn process(&mut self, input: [f32; 2], mix: f32) -> [f32; 2] {
        self.buffer[self.at] = (input[0] + input[1]) * 0.5;
        let sway = self.lfo.sine();
        self.lfo.advance(self.step);
        let size = self.buffer.len();
        let read = |sway: f32| {
            let delay = (Self::CENTRE + Self::DEPTH * sway) * self.sample_rate;
            let (whole, part) = (delay as usize, delay.fract());
            let tap = |back: usize| self.buffer[(self.at + size - back) % size];
            tap(whole) + (tap(whole + 1) - tap(whole)) * part
        };
        let wet = [read(sway), read(-sway)];
        self.at = (self.at + 1) % size;
        let level = 1.0 / (1.0 + mix * mix).sqrt();
        [(input[0] + wet[0] * mix) * level, (input[1] + wet[1] * mix) * level]
    }
}

/// Soft saturation. Quiet sounds pass unchanged and loud ones round off.
#[inline]
pub fn saturate(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// Stereo echo. Repeats alternate sides and get darker.
#[derive(Clone, Debug)]
pub struct Delay {
    buffers: [Vec<f32>; 2],
    at: usize,
    length: usize,
    feedback: f32,
    damp: [f32; 2],
    sample_rate: f32,
}

impl Delay {
    pub const MAX_SECONDS: f32 = 1.0;

    pub fn new(sample_rate: f32) -> Self {
        let n = (Self::MAX_SECONDS * sample_rate) as usize + 1;
        Self { buffers: [vec![0.0; n], vec![0.0; n]], at: 0, length: n, feedback: 0.0, damp: [0.0; 2], sample_rate }
    }

    /// Sets the time and feedback, and clears the echoes.
    pub fn configure(&mut self, seconds: f32, feedback: f32) {
        let seconds = if seconds.is_finite() { seconds.clamp(0.001, Self::MAX_SECONDS) } else { Self::MAX_SECONDS };
        self.length = ((seconds * self.sample_rate) as usize).clamp(1, self.buffers[0].len());
        self.feedback = if feedback.is_finite() { feedback.clamp(0.0, 0.8) } else { 0.0 };
        self.at = 0;
        self.damp = [0.0; 2];
        self.buffers.iter_mut().for_each(|b| b.fill(0.0));
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> [f32; 2] {
        let out = [self.buffers[0][self.at], self.buffers[1][self.at]];
        for (d, x) in self.damp.iter_mut().zip(out) {
            *d = flush(*d + (x - *d) * 0.35);
        }
        self.buffers[0][self.at] = input + self.damp[1] * self.feedback;
        self.buffers[1][self.at] = self.damp[0] * self.feedback.max(0.3);
        self.at = if self.at + 1 >= self.length { 0 } else { self.at + 1 };
        out
    }
}

/// Peak limiter with a short look-ahead. A safety stage that should rarely act.
#[derive(Clone, Debug)]
pub struct Limiter {
    buffer: Vec<[f32; 2]>,
    at: usize,
    ceiling: f32,
    gain: f32,
    target: f32,
    hold: usize,
    release: f32,
}

impl Limiter {
    pub fn new(ceiling: f32, sample_rate: f32) -> Self {
        let look = ((sample_rate * 0.003) as usize).max(8);
        Self {
            buffer: vec![[0.0; 2]; look],
            at: 0,
            ceiling,
            gain: 1.0,
            target: 1.0,
            hold: 0,
            release: 1.0 - (-1.0 / (0.25 * sample_rate)).exp(),
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        let input = input.map(|x| if x.is_finite() { x } else { 0.0 });
        let look = self.buffer.len();
        let needed = self.ceiling / input[0].abs().max(input[1].abs()).max(self.ceiling);
        if needed <= self.target {
            (self.target, self.hold) = (needed, look);
        } else if self.hold > 0 {
            self.hold -= 1;
        } else {
            self.target += (1.0 - self.target) * self.release;
        }
        if self.gain > self.target {
            // Reaches the target within the look-ahead time.
            self.gain = (self.gain - (self.gain - self.target) * 6.0 / look as f32).max(self.target);
        } else {
            self.gain = self.target;
        }
        let delayed = core::mem::replace(&mut self.buffer[self.at], input);
        self.at = (self.at + 1) % look;
        delayed.map(|x| (x * self.gain).clamp(-self.ceiling, self.ceiling))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        rng::Rng,
        testing::{SR, total_power},
    };

    fn impulse(r: &mut Reverb, n: usize) -> Vec<[f32; 2]> {
        (0..n).map(|i| r.process(if i == 0 { [1.0; 2] } else { [0.0; 2] })).collect()
    }

    #[test]
    fn reverb_decays_at_the_requested_time() {
        for (rate, seconds) in [(48_000.0, 2.0), (48_000.0, 6.0), (44_100.0, 3.0)] {
            let mut r = Reverb::new(rate);
            r.configure(seconds, rate * 0.45);
            let x: Vec<f32> = impulse(&mut r, (rate * seconds) as usize).iter().map(|v| v[0]).collect();
            let window = (rate * 0.1) as usize;
            let level = |s: f32| 10.0 * total_power(&x[(s * rate) as usize..][..window]).log10();
            let (a, b) = (seconds * 0.15, seconds * 0.65);
            let measured = 60.0 * f64::from(b - a) / (level(a) - level(b));
            assert!((measured / f64::from(seconds) - 1.0).abs() < 0.15, "{measured} want {seconds}");
        }
    }

    #[test]
    fn reverb_tail_is_dense_and_decorrelated() {
        let mut r = Reverb::new(SR);
        r.configure(4.0, 12_000.0);
        let x = impulse(&mut r, 48_000);
        let late = &x[24_000..];
        let rms = (late.iter().map(|v| v[0] * v[0]).sum::<f32>() / late.len() as f32).sqrt();
        let quiet = late.iter().filter(|v| v[0].abs() < rms * 0.01).count();
        assert!(quiet < late.len() / 10, "{quiet} near-silent samples, so the tail is sparse");
        let dot = |i: usize, j: usize| late.iter().map(|v| v[i] * v[j]).sum::<f32>();
        assert!((dot(0, 1) / (dot(0, 0) * dot(1, 1)).sqrt()).abs() < 0.2);
    }

    #[test]
    fn tails_reach_true_silence() {
        let (mut r, mut d) = (Reverb::new(SR), Delay::new(SR));
        r.configure(0.3, 4000.0);
        d.configure(0.05, 0.5);
        d.process(1.0);
        impulse(&mut r, 1);
        for _ in 0..SR as usize * 8 {
            r.process([0.0; 2]);
            d.process(0.0);
        }
        assert_eq!((r.process([0.0; 2]), d.process(0.0)), ([0.0; 2], [0.0; 2]));
    }

    #[test]
    fn delay_repeats_on_alternate_sides() {
        let mut d = Delay::new(SR);
        d.configure(0.01, 0.5);
        let x: Vec<[f32; 2]> = (0..1500).map(|i| d.process(if i == 0 { 1.0 } else { 0.0 })).collect();
        assert_eq!(x[480], [1.0, 0.0]);
        assert!(x[960][1] > 0.1 && x[960][0] == 0.0);
    }

    #[test]
    fn limiter_holds_the_ceiling_and_leaves_quiet_sound_alone() {
        let mut l = Limiter::new(0.8, SR);
        let mut r = Rng::new(4);
        for _ in 0..100_000 {
            let y = l.process([r.bipolar() * 6.0, r.bipolar()]);
            assert!(y[0].abs() <= 0.8 && y[1].abs() <= 0.8);
        }
        let mut l = Limiter::new(0.8, SR);
        let look = (SR * 0.003) as usize;
        let x: Vec<f32> = (0..5000).map(|_| r.bipolar() * 0.5).collect();
        let y: Vec<f32> = x.iter().map(|v| l.process([*v; 2])[0]).collect();
        assert_eq!(&x[..5000 - look], &y[look..]);
    }

    #[test]
    fn bad_input_cannot_get_through() {
        let mut l = Limiter::new(0.8, SR);
        for x in [f32::NAN, f32::INFINITY, -f32::INFINITY].repeat(200) {
            assert!(l.process([x; 2]).iter().all(|v| v.is_finite()));
        }
        let (mut r, mut d) = (Reverb::new(SR), Delay::new(SR));
        r.configure(f32::NAN, f32::NAN);
        d.configure(f32::INFINITY, f32::NAN);
        assert!(r.process([1.0; 2])[0].is_finite() && d.process(1.0)[0].is_finite());
    }

    #[test]
    fn chorus_widens_and_keeps_the_level() {
        let mut c = Chorus::new(48_000.0);
        let mut noise = crate::rng::Rng::new(3);
        let (mut before, mut after, mut side) = (0.0, 0.0, 0.0);
        for _ in 0..480_000 {
            let x = noise.bipolar();
            let y = c.process([x, x], 0.7);
            before += 2.0 * x * x;
            after += y[0] * y[0] + y[1] * y[1];
            side += (y[0] - y[1]).powi(2);
        }
        let change = 10.0 * (after / before).log10();
        // Reading between samples dulls the top of white noise a little.
        assert!(change.abs() < 0.6, "{change} dB");
        assert!(side / after > 0.05);
    }

    #[test]
    fn saturation_is_smooth_and_bounded() {
        assert!((saturate(0.05) - 0.05).abs() < 1e-4);
        let x: Vec<f32> = (-500..=500).map(|i| saturate(i as f32 / 100.0)).collect();
        assert!(x.windows(2).all(|w| w[1] >= w[0] - 1e-6) && x[1000] < 1.0001);
    }
}
