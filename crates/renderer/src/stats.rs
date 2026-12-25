//! Streaming measurements, so that a 90-minute session needs little memory.

use std::f64::consts::{PI, TAU};

const FFT: usize = 8192;
const BANDS: usize = 9;
const ONSET_BANDS: usize = 7;

#[derive(Clone, Copy)]
struct Section {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Section {
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }
}

/// The two ITU-R BS.1770 weighting filters, designed for any sample rate.
fn k_weighting(rate: f64) -> [Section; 2] {
    let (k, q, v) = ((PI * 1681.974450955533 / rate).tan(), 0.7071752369554196, 10f64.powf(3.999843853973347 / 20.0));
    let (vb, a0) = (v.powf(0.4996667741545416), 1.0 + k / q + k * k);
    let shelf = Section {
        b: [(v + vb * k / q + k * k) / a0, 2.0 * (k * k - v) / a0, (v - vb * k / q + k * k) / a0],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        z: [0.0; 2],
    };
    let (k, q) = ((PI * 38.13547087602444 / rate).tan(), 0.5003270373238773);
    let a0 = 1.0 + k / q + k * k;
    [shelf, Section { b: [1.0, -2.0, 1.0], a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0], z: [0.0; 2] }]
}

/// One octave wide.
fn band_pass(hz: f64, rate: f64) -> Section {
    let w = TAU * hz.min(rate * 0.4) / rate;
    let alpha = w.sin() / (2.0 * std::f64::consts::SQRT_2);
    let a0 = 1.0 + alpha;
    Section { b: [alpha / a0, 0.0, -alpha / a0], a: [-2.0 * w.cos() / a0, (1.0 - alpha) / a0], z: [0.0; 2] }
}

pub struct Stats {
    rate: f64,
    weighting: [[Section; 2]; 2],
    frames: u64,
    /// K-weighted energy in 20 ms steps.
    steps: Vec<f32>,
    step_energy: f64,
    /// Mono energy in octave bands from 125 Hz, in the same steps.
    band_steps: [Vec<f32>; ONSET_BANDS],
    band_filters: [[Section; 2]; ONSET_BANDS],
    band_energy: [f64; ONSET_BANDS],
    step_len: u64,
    history: [Vec<f32>; 2],
    spectrum: Vec<f64>,
    interp: Vec<[f32; 16]>,
    tail: [[f32; 16]; 2],
    pub true_peak: f32,
    pub bad_samples: u64,
    products: [f64; 3],
    sums: [f64; 2],
}

#[derive(Debug, Clone)]
pub struct Report {
    pub lufs: f64,
    pub true_peak_db: f64,
    pub low_share: f64,
    pub centroid: f64,
    pub correlation: f64,
    pub onsets_per_minute: f64,
    pub swing: f64,
    /// Loudness of the last tenth minus that of the first tenth.
    pub creep: f64,
    pub dc: f64,
    pub bad_samples: u64,
    /// Share of energy in narrow peaks: near 0 for noise and near 1 for tones.
    pub tonal: f64,
    /// Octave-band levels from 63 Hz to 16 kHz, relative to the total, in dB.
    pub bands: [f64; BANDS],
}

fn db(power: f64) -> f64 {
    10.0 * power.max(1e-20).log10()
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    sorted.get(((sorted.len().max(1) - 1) as f64 * p) as usize).copied().unwrap_or(0.0)
}

impl Stats {
    pub fn new(rate: f32) -> Self {
        let rate = f64::from(rate);
        let interp = (1..4)
            .map(|phase| {
                core::array::from_fn(|i| {
                    let t = i as f64 - 7.0 - f64::from(phase) / 4.0;
                    let window = 0.5 + 0.5 * (PI * t / 8.5).cos();
                    ((PI * t).sin() / (PI * t) * window) as f32
                })
            })
            .collect();
        Self {
            rate,
            weighting: [k_weighting(rate); 2],
            frames: 0,
            steps: Vec::new(),
            step_energy: 0.0,
            band_steps: Default::default(),
            band_filters: core::array::from_fn(|i| [band_pass(125.0 * f64::powi(2.0, i as i32), rate); 2]),
            band_energy: [0.0; ONSET_BANDS],
            step_len: (rate * 0.02) as u64,
            history: [Vec::with_capacity(FFT), Vec::with_capacity(FFT)],
            spectrum: vec![0.0; FFT / 2],
            interp,
            tail: [[0.0; 16]; 2],
            true_peak: 0.0,
            bad_samples: 0,
            products: [0.0; 3],
            sums: [0.0; 2],
        }
    }

    pub fn add(&mut self, left: &[f32], right: &[f32]) {
        for (l, r) in left.iter().zip(right) {
            let frame = [*l, *r];
            for (side, &x) in frame.iter().enumerate() {
                self.bad_samples += u64::from(!x.is_finite());
                let y = self.weighting[side].iter_mut().fold(f64::from(x), |x, s| s.run(x));
                self.step_energy += y * y;
                let tail = &mut self.tail[side];
                tail.copy_within(1.., 0);
                tail[15] = x;
                self.true_peak = self.true_peak.max(x.abs());
                // Between-sample peaks matter only near the ceiling.
                if x.abs() > 0.25 {
                    for taps in &self.interp {
                        let y: f32 = taps.iter().zip(tail.iter()).map(|(a, b)| a * b).sum();
                        self.true_peak = self.true_peak.max(y.abs());
                    }
                }
                self.sums[side] += f64::from(x);
                // One spectrum per second is plenty.
                if self.frames % (self.rate as u64) < FFT as u64 {
                    self.history[side].push(x);
                }
            }
            for (filter, energy) in self.band_filters.iter_mut().zip(&mut self.band_energy) {
                let y = filter.iter_mut().fold(f64::from(l + r) / 2.0, |x, f| f.run(x));
                *energy += y * y;
            }
            self.products[0] += f64::from(l * r);
            self.products[1] += f64::from(l * l);
            self.products[2] += f64::from(r * r);
            self.frames += 1;
            if self.frames.is_multiple_of(self.step_len) {
                self.steps.push((self.step_energy / self.step_len as f64) as f32);
                self.step_energy = 0.0;
                for (steps, energy) in self.band_steps.iter_mut().zip(&mut self.band_energy) {
                    steps.push((std::mem::take(energy) / self.step_len as f64) as f32);
                }
            }
            if self.history[0].len() == FFT {
                self.add_spectrum();
            }
        }
    }

    fn add_spectrum(&mut self) {
        // Left goes in the real part and right in the imaginary part. The sum of
        // both power spectra is (|X[k]|^2 + |X[N-k]|^2) / 2.
        let mut x: Vec<[f64; 2]> = (0..FFT)
            .map(|i| {
                let w = 0.5 - 0.5 * (TAU * i as f64 / FFT as f64).cos();
                [f64::from(self.history[0][i]) * w, f64::from(self.history[1][i]) * w]
            })
            .collect();
        fft(&mut x);
        let power = |c: [f64; 2]| c[0] * c[0] + c[1] * c[1];
        for k in 1..FFT / 2 {
            self.spectrum[k] += (power(x[k]) + power(x[FFT - k])) / 2.0;
        }
        self.history.iter_mut().for_each(Vec::clear);
    }

    fn loudness(steps: &[f32]) -> f64 {
        // 400 ms windows every 100 ms, gated at -70 LUFS and then at -10 LU.
        let blocks: Vec<f64> = steps.windows(20).step_by(5).map(|w| w.iter().map(|x| f64::from(*x)).sum::<f64>() / 20.0).collect();
        let gate = |limit: f64| {
            let kept: Vec<f64> = blocks.iter().copied().filter(|e| db(*e) - 0.691 > limit).collect();
            if kept.is_empty() { -120.0 } else { db(kept.iter().sum::<f64>() / kept.len() as f64) - 0.691 }
        };
        gate(gate(-70.0) - 10.0)
    }

    fn tonal(&self) -> f64 {
        const REACH: usize = 12;
        let peaks: f64 = (REACH..self.spectrum.len() - REACH)
            .filter(|k| {
                let mut near = self.spectrum[k - REACH..=k + REACH].to_vec();
                near.sort_by(f64::total_cmp);
                self.spectrum[*k] > near[REACH / 2] * 6.0
            })
            .map(|k| self.spectrum[k])
            .sum();
        peaks / self.spectrum.iter().sum::<f64>().max(1e-30)
    }

    /// Counts moments when some octave band rises more than noise would.
    /// Looking at bands finds a new note under others that still ring. The
    /// short window finds fast notes and the long one finds soft attacks.
    fn onsets(&self) -> usize {
        self.rises(4, 1, 2).max(self.rises(10, 2, 5))
    }

    /// Compares `after` steps with the `before` steps ahead of a gap.
    fn rises(&self, before: usize, gap: usize, after: usize) -> usize {
        let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
        let mut hits = vec![false; self.band_steps[0].len()];
        for (i, steps) in self.band_steps.iter().enumerate() {
            let level: Vec<f64> = steps.iter().map(|e| db(f64::from(*e) + 1e-10)).collect();
            let rise: Vec<f64> = level.windows(before + gap + after).map(|w| mean(&w[before + gap..]) - mean(&w[..before])).collect();
            // Steady sound: the lower half of the distribution shows its normal
            // variation, because notes widen only the upper half.
            let mut sorted = rise.clone();
            sorted.sort_by(f64::total_cmp);
            let middle = percentile(&sorted, 0.5);
            let measured = middle + 5.0 * (middle - percentile(&sorted, 0.16));
            // Fast decays widen the lower half too. Gaussian noise in one octave
            // for 20 ms has this much variation in dB, which bounds the limit.
            let freedom = 2.0 * 0.707 * 125.0 * f64::powi(2.0, i as i32) * 0.02;
            let noise = 4.34 * (2.0 / freedom).sqrt() * (1.0 / before as f64 + 1.0 / after as f64).sqrt();
            let limit = measured.min((5.0 * noise).max(3.0)).max(2.0);
            // Two held notes that beat rise quickly out of each quiet moment, but
            // only a new note takes the band above its usual level.
            let mut usual = level.clone();
            usual.sort_by(f64::total_cmp);
            let usual = percentile(&usual, 0.5);
            for ((hit, r), w) in hits.iter_mut().zip(rise).zip(level.windows(before + gap + after)) {
                *hit |= r > limit && mean(&w[before + gap..]) > usual;
            }
        }
        let (mut count, mut rest) = (0, 0);
        for hit in hits {
            if rest > 0 {
                rest -= 1;
            } else if hit {
                (count, rest) = (count + 1, before + 1);
            }
        }
        count
    }

    pub fn report(&self) -> Report {
        let hz = |k: usize| k as f64 * self.rate / FFT as f64;
        let share = |lo: f64, hi: f64| (1..FFT / 2).filter(|k| (lo..hi).contains(&hz(*k))).map(|k| self.spectrum[k]).sum::<f64>();
        let total = share(20.0, self.rate).max(1e-30);
        let mut seconds: Vec<f64> =
            self.steps.as_chunks::<50>().0.iter().map(|c| db(c.iter().map(|x| f64::from(*x)).sum::<f64>() / 50.0) - 0.691).collect();
        seconds.sort_by(f64::total_cmp);
        let tenth = self.steps.len() / 10;
        Report {
            lufs: Self::loudness(&self.steps),
            true_peak_db: 20.0 * f64::from(self.true_peak.max(1e-9)).log10(),
            low_share: share(20.0, 200.0) / total,
            centroid: (1..FFT / 2).filter(|k| hz(*k) >= 20.0).map(|k| self.spectrum[k] * hz(k)).sum::<f64>() / total,
            correlation: self.products[0] / (self.products[1] * self.products[2]).sqrt().max(1e-30),
            onsets_per_minute: self.onsets() as f64 / (self.steps.len() as f64 * 0.02 / 60.0),
            swing: percentile(&seconds, 0.95) - percentile(&seconds, 0.05),
            creep: Self::loudness(&self.steps[self.steps.len() - tenth..]) - Self::loudness(&self.steps[..tenth]),
            dc: self.sums.iter().map(|s| (s / self.frames.max(1) as f64).abs()).fold(0.0, f64::max),
            bad_samples: self.bad_samples,
            tonal: self.tonal(),
            bands: core::array::from_fn(|i| {
                let centre = 62.5 * f64::powi(2.0, i as i32);
                db(share(centre / 2f64.sqrt(), centre * 2f64.sqrt()) / total).max(-60.0)
            }),
        }
    }
}

fn fft(x: &mut [[f64; 2]]) {
    let n = x.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            x.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= n {
        let half = size / 2;
        for k in 0..half {
            let (s, c) = (-TAU * k as f64 / size as f64).sin_cos();
            for start in (k..n).step_by(size) {
                let (a, b) = (x[start], x[start + half]);
                let t = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                x[start] = [a[0] + t[0], a[1] + t[1]];
                x[start + half] = [a[0] - t[0], a[1] - t[1]];
            }
        }
        size *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(rate: f32, seconds: f32, f: impl Fn(f64) -> [f64; 2]) -> Report {
        let mut s = Stats::new(rate);
        for i in 0..(rate * seconds) as u64 {
            let [l, r] = f(i as f64 / f64::from(rate));
            s.add(&[l as f32], &[r as f32]);
        }
        s.report()
    }

    #[test]
    fn a_stereo_1_khz_sine_at_minus_23_dbfs_reads_minus_23_lufs() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let a = 10f64.powf(-23.0 / 20.0);
            let r = measure(rate, 10.0, |t| [a * (TAU * 1000.0 * t).sin(); 2]);
            assert!((r.lufs + 23.0).abs() < 0.1, "{rate}: {}", r.lufs);
            assert!((r.centroid - 1000.0).abs() < 5.0 && r.low_share < 0.001 && r.correlation > 0.999);
        }
    }

    #[test]
    fn true_peak_sees_between_samples() {
        // A quarter-rate sine sampled at 45 degrees never reaches its own peak.
        let r = measure(48_000.0, 1.0, |t| [0.8 * (TAU * 12_000.0 * t + PI / 4.0).sin(); 2]);
        assert!(r.tonal > 0.95);
        assert!((r.true_peak_db - 20.0 * 0.8f64.log10()).abs() < 0.3, "{}", r.true_peak_db);
    }

    #[test]
    fn onsets_count_notes_and_ignore_steady_tones() {
        let note = |t: f64| (TAU * 400.0 * t).sin() * 0.1;
        let pulses = measure(48_000.0, 30.0, |t| [note(t) * (0.02 + (-(t % 0.5) * 12.0).exp()); 2]);
        assert!((pulses.onsets_per_minute - 120.0).abs() < 5.0, "{}", pulses.onsets_per_minute);
        assert_eq!(measure(48_000.0, 30.0, |t| [note(t); 2]).onsets_per_minute, 0.0);
        // Overlapping notes at different pitches, as in an arpeggio.
        let ringing = |t: f64, k: f64| {
            let age = t - k * 0.25;
            if age < 0.0 { 0.0 } else { (TAU * 220.0 * (1.0 + k % 4.0) * age).sin() * (-age * 3.0).exp() * 0.1 }
        };
        let chords = measure(48_000.0, 30.0, |t| [(0..8).map(|j| ringing(t, (t / 0.25).floor() - f64::from(j))).sum(); 2]);
        assert!((chords.onsets_per_minute - 240.0).abs() < 12.0, "{}", chords.onsets_per_minute);
    }

    #[test]
    fn onsets_count_fast_notes_with_fast_decays() {
        // Sixteenths at 112 BPM on four pitches.
        let step = 15.0 / 112.0;
        let notes = measure(48_000.0, 30.0, |t| {
            let k = (t / step).floor();
            [(TAU * [220.0, 440.0, 330.0, 880.0][k as usize % 4] * t).sin() * (-(t - k * step) * 15.0).exp() * 0.1; 2]
        });
        assert!((notes.onsets_per_minute - 448.0).abs() < 45.0, "{}", notes.onsets_per_minute);
    }

    #[test]
    fn beating_between_held_notes_is_not_an_onset() {
        // The second partial of one voice against the third of another, which is
        // 5 dB lower when partials fall by 9 dB per octave. Equal levels would
        // cancel fully and still count.
        let beat = measure(48_000.0, 30.0, |t| [((TAU * 440.0 * t).sin() + 0.55 * (TAU * 440.5 * t).sin()) * 0.1; 2]);
        assert_eq!(beat.onsets_per_minute, 0.0);
    }

    #[test]
    fn steady_dark_noise_has_no_onsets() {
        let (mut state, mut low, mut s) = (1u32, 0.0f32, Stats::new(48_000.0));
        for _ in 0..48_000 * 120 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            low += ((state >> 8) as f32 / 8_388_608.0 - 1.0 - low) * 0.03;
            s.add(&[low], &[low]);
        }
        let r = s.report();
        assert!(r.onsets_per_minute < 1.0 && r.tonal < 0.02, "{} {}", r.onsets_per_minute, r.tonal);
    }

    #[test]
    fn low_share_splits_two_equal_tones() {
        let r = measure(48_000.0, 10.0, |t| [0.1 * (TAU * 100.0 * t).sin(), 0.1 * (TAU * 1000.0 * t).sin()]);
        assert!((r.low_share - 0.5).abs() < 0.01 && r.correlation.abs() < 0.01);
    }
}
