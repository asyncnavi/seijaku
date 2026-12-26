//! Decides when notes happen. All choices use the seeded generator and whole
//! step counts.

use crate::{
    BLOCK,
    composition::{Chord, Melody},
    evolution::{Evolution, Target},
    notes::{NoteOn, Notes},
    preset::{Part, Score},
};
use seijaku_dsp::rng::Rng;

const STEPS_PER_BAR: u64 = 16;

/// Sixteenth notes, placed on exact samples so that tempo never drifts.
#[derive(Clone, Debug)]
struct Clock {
    samples_per_step: f64,
    step: u64,
    sample: u64,
}

impl Clock {
    /// The step that falls in this block, with its offset in samples.
    fn tick(&mut self) -> Option<(u64, u32)> {
        let due = (self.step as f64 * self.samples_per_step) as u64;
        let end = self.sample + BLOCK as u64;
        let hit = (due < end).then(|| (self.step, (due - self.sample) as u32));
        self.step += u64::from(hit.is_some());
        self.sample = end;
        hit
    }
}

const MOTIF: usize = 8;

pub struct Sequencer {
    score: Score,
    clock: Clock,
    rng: Rng,
    now: Option<(u64, u32)>,
    /// Scale positions of the two motifs, or of the arpeggio pattern.
    patterns: [[u8; MOTIF]; 2],
    melody: Melody,
    /// Blocks since the last free note.
    since: u32,
    sample_rate: f32,
    /// Which rhythm the keys play, and whether single notes answer them.
    keys: usize,
    answers: bool,
    /// Semitones added to notes that do not come from the chord.
    shift: i8,
}

impl Sequencer {
    pub fn new(score: Score, shift: i8, sample_rate: f32, rng: Rng) -> Self {
        let bpm = match score {
            Score::Pulse { bpm, .. } | Score::Groove { bpm, .. } | Score::Arp { bpm, .. } | Score::Motifs { bpm, .. } => bpm,
            Score::None | Score::Bells { .. } => 1.0,
        };
        let clock = Clock { samples_per_step: f64::from(sample_rate) * 15.0 / f64::from(bpm), step: 0, sample: 0 };
        let patterns = match score {
            Score::Arp { pattern, .. } => [pattern; 2],
            Score::Motifs { motifs, .. } => motifs,
            _ => [[0; MOTIF]; 2],
        };
        Self {
            score,
            clock,
            rng,
            now: None,
            patterns,
            melody: Melody::new(4),
            since: u32::MAX / 2,
            sample_rate,
            keys: 0,
            answers: false,
            shift,
        }
    }

    /// Advance the clock. Returns the number of a bar that starts in this block.
    pub fn tick(&mut self) -> Option<u64> {
        self.now = match self.score {
            Score::None | Score::Bells { .. } => None,
            _ => self.clock.tick(),
        };
        self.now.filter(|(step, _)| step.is_multiple_of(STEPS_PER_BAR)).map(|(step, _)| step / STEPS_PER_BAR)
    }

    pub fn play(&mut self, chord: &Chord, notes: &mut Notes, evolution: &Evolution, seconds: f64) {
        let level = evolution.get(Target::NoteLevel);
        let cutoff = evolution.get(Target::NoteCutoff);
        let density = 1.0 + evolution.get(Target::Density);
        // Parts fade in one after another during the first minutes.
        let enter = |from: f64, over: f64| seijaku_dsp::envelope::smoothstep(((seconds - from) / over) as f32);
        let drums = evolution.get(Target::Drums);

        if let Score::Bells { part, scale, per_minute, min_gap, max_gap } = self.score {
            self.since = self.since.saturating_add(1);
            let elapsed = self.since as f32 * BLOCK as f32 / self.sample_rate;
            // Raised so that the average includes the minimum gap.
            let mean = (60.0 / (per_minute * density) - min_gap).max(0.1);
            let chance = BLOCK as f32 / self.sample_rate / mean;
            if elapsed >= max_gap || (elapsed >= min_gap && self.rng.chance(chance)) {
                self.since = 0;
                let shift = (evolution.get(Target::Register) / 2.0) as i32;
                let i = self.melody.next(scale.len() - 2, &mut self.rng) as i32 + 1 + shift;
                let note = scale[i.clamp(0, scale.len() as i32 - 1) as usize].saturating_add_signed(self.shift);
                let (velocity, pan) = (self.rng.range((0.45, 1.0)), self.rng.bipolar() * 0.8);
                notes.play(NoteOn { part, note, velocity, pan, wait: 0, cutoff, gain_db: level, cents: 0.0 });
            }
            return;
        }

        let Some((step, wait)) = self.now else { return };
        let mut on = |part: &'static Part, note: u8, velocity: f32, extra: u32, gain_db: f32, pan: f32, cents: f32| {
            if velocity > 0.002 {
                notes.play(NoteOn { part, note, velocity, pan, wait: wait + extra, cutoff, gain_db, cents });
            }
        };
        let tones = chord.notes();
        match self.score {
            Score::None | Score::Bells { .. } => {}
            Score::Pulse { part, note, .. } => {
                if step.is_multiple_of(4) {
                    on(part, note.saturating_add_signed(self.shift), enter(0.0, 20.0), 0, level, 0.0, 0.0);
                }
            }
            Score::Groove { keys, bass, kick, brush, swing, humanise, .. } => {
                let at = (step % 32) as usize;
                let late = if step % 2 == 1 { ((swing - 0.5) * 2.0 * self.clock.samples_per_step as f32) as u32 } else { 0 };
                let human = |rng: &mut Rng| late + (rng.unit() * humanise * self.sample_rate) as u32;
                // Chords land on the beat once per bar and between beats elsewhere.
                const KEYS: [&[(usize, f32)]; 3] = [
                    &[(0, 0.95), (6, 0.5), (11, 0.7), (16, 0.85), (22, 0.55), (27, 0.4)],
                    &[(0, 0.9), (3, 0.45), (10, 0.7), (16, 0.8), (19, 0.45), (26, 0.6)],
                    &[(0, 1.0), (10, 0.55), (16, 0.85), (27, 0.5)],
                ];
                /// Position, chord tone and strength of the answer.
                const ANSWER: &[(usize, usize, f32)] = &[(20, 3, 0.5), (23, 4, 0.6), (26, 2, 0.45), (30, 3, 0.35)];
                if step % 64 == 0 && step > 0 {
                    self.keys = self.rng.below(KEYS.len());
                    self.answers = self.rng.chance(0.4);
                }
                const BASS: &[(usize, f32)] = &[(0, 1.0), (7, 0.6), (10, 0.7), (16, 0.95), (23, 0.55), (26, 0.7)];
                const KICK: &[(usize, f32)] = &[(0, 1.0), (10, 0.65), (16, 0.9), (23, 0.5)];
                const BRUSH: &[(usize, f32)] = &[
                    (2, 0.25),
                    (4, 1.0),
                    (6, 0.3),
                    (10, 0.25),
                    (12, 0.95),
                    (15, 0.3),
                    (18, 0.25),
                    (20, 1.0),
                    (22, 0.3),
                    (28, 0.95),
                    (30, 0.35),
                ];
                let hit = |pattern: &[(usize, f32)]| pattern.iter().find(|(s, _)| *s == at).map(|(_, v)| *v);
                let first = at == 0;
                if let Some(v) = hit(KEYS[self.keys]).filter(|_| first || self.rng.chance(0.88)) {
                    let v = v * self.rng.range((0.75, 1.0)) * enter(0.0, 2.0);
                    // A slight roll from low to high.
                    let start = human(&mut self.rng);
                    for (i, &note) in tones.iter().skip(1).enumerate() {
                        let roll = (i as f32 * 0.008 * self.sample_rate) as u32;
                        // No two strikes are quite the same.
                        let v = v * self.rng.range((0.85, 1.0));
                        on(keys, note, v, start + roll, level, i as f32 * 0.2 - 0.3, self.rng.bipolar() * 2.5);
                    }
                }
                if self.answers
                    && step % 64 >= 32
                    && let Some((_, tone, v)) = ANSWER.iter().find(|(s, ..)| *s == at).filter(|_| self.rng.chance(0.8))
                {
                    on(keys, tones[*tone] + 12, *v, human(&mut self.rng), level, 0.35, self.rng.bipolar() * 2.5);
                }
                if let Some(v) = hit(BASS).filter(|_| first || self.rng.chance(0.8)) {
                    on(bass, tones[0], v * enter(20.0, 40.0), human(&mut self.rng), 0.0, 0.0, 0.0);
                }
                if let Some(v) = hit(KICK).filter(|_| first || self.rng.chance(0.9)) {
                    on(kick, 0, v * enter(60.0, 60.0), late, drums, 0.0, 0.0);
                }
                if let Some(v) = hit(BRUSH).filter(|_| self.rng.chance(0.85)) {
                    on(brush, 0, v * enter(90.0, 90.0), human(&mut self.rng), drums, 0.15, self.rng.bipolar() * 300.0);
                }
            }
            Score::Arp { arp, bass, kick, hat, bass_steps, kick_steps, hat_steps, .. } => {
                let bar = step / STEPS_PER_BAR;
                let at = (step % STEPS_PER_BAR) as usize;
                if at == 0 && bar > 0 && bar.is_multiple_of(4) {
                    let i = self.rng.below(MOTIF);
                    self.patterns[0][i] = self.rng.below(6) as u8;
                }
                let index = (step % MOTIF as u64) as usize;
                let accent = if step % 3 == 0 { 1.0 } else { 0.6 };
                // Even density changes keep the accents and thin the rest.
                let sounding = step % 3 == 0 || self.rng.chance(0.72 * density);
                let upper = &tones[1..];
                if sounding && !upper.is_empty() {
                    let tone = usize::from(self.patterns[0][index]);
                    let note = upper[tone % upper.len()] + 12 * (tone / upper.len()) as u8;
                    let v = accent * self.rng.range((0.8, 1.0)) * enter(0.0, 2.0);
                    on(arp, note, v, 0, level, 0.0, 0.0);
                }
                if bass_steps[usize::from(bar % 4 == 3)].contains(&at) {
                    let v = if at.is_multiple_of(8) { 1.0 } else { 0.7 };
                    on(bass, tones[0], v * enter(15.0, 30.0), 0, 0.0, 0.0, 0.0);
                }
                if kick_steps.contains(&at) {
                    on(kick, 0, enter(45.0, 60.0), 0, drums, 0.0, 0.0);
                }
                // Now and then a quiet extra hat. No two hits are quite the same.
                let hit = hat_steps.iter().find(|(s, _)| *s == at).map(|(_, v)| *v);
                if let Some(v) = hit.or_else(|| (at % 2 == 1 && self.rng.chance(0.12)).then_some(0.35)) {
                    let v = v * self.rng.range((0.75, 1.0)) * enter(75.0, 60.0);
                    on(hat, 0, v, 0, drums, 0.2, self.rng.bipolar() * 250.0);
                }
            }
            Score::Motifs { a, b, motifs, scale, density: base, .. } => {
                let bar = step / STEPS_PER_BAR;
                if step.is_multiple_of(STEPS_PER_BAR) && bar > 0 {
                    // The first motifs return about every 20 minutes.
                    if bar.is_multiple_of(460) {
                        self.patterns = motifs;
                    } else if bar.is_multiple_of(8) {
                        let (which, limit) = if self.rng.chance(0.5) { (0, 5) } else { (1, MOTIF) };
                        let i = self.rng.below(limit);
                        let change = [1, 2, -1, -2][self.rng.below(4)];
                        let (low, high) = if which == 0 { (6, 12) } else { (2, 8) };
                        let old = i32::from(self.patterns[which][i]);
                        self.patterns[which][i] = (old + change).clamp(low, high) as u8;
                    }
                }
                if step % 2 == 0 {
                    let eighth = step / 2;
                    for (which, part, length, start, over) in [(0, a, 5, 0.0, 3.0), (1, b, MOTIF as u64, 25.0, 20.0)] {
                        let i = (eighth % length) as usize;
                        if i == 0 || self.rng.chance(base * density) {
                            let v = if i == 0 { 1.0 } else { self.rng.range((0.5, 0.85)) } * enter(start, over);
                            let note = scale[usize::from(self.patterns[which][i]).min(scale.len() - 1)].saturating_add_signed(self.shift);
                            on(part, note, v, 0, level, 0.0, 0.0);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_stays_exact_for_90_minutes() {
        let samples_per_step = 48_000.0 * 15.0 / 74.0;
        let mut clock = Clock { samples_per_step, step: 0, sample: 0 };
        let blocks = 90 * 60 * 48_000 / BLOCK as u64;
        let mut steps = 0;
        for block in 0..blocks {
            if let Some((step, offset)) = clock.tick() {
                assert_eq!(step, steps);
                let at = (block * BLOCK as u64 + u64::from(offset)) as f64;
                assert!((at - step as f64 * samples_per_step).abs() <= 1.0);
                steps += 1;
            }
        }
        assert_eq!(steps, 90 * 74 * 4);
    }
}
