//! Chooses chords. Works in whole note numbers and block counts, so the result
//! is identical on every platform.

use crate::preset::{Harmony, Hold};
use seijaku_dsp::rng::Rng;

pub const MAX_NOTES: usize = 5;

/// Up to five MIDI notes, lowest first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chord {
    notes: [u8; MAX_NOTES],
    len: usize,
}

impl Chord {
    pub fn new(notes: &[u8]) -> Self {
        let len = notes.len().min(MAX_NOTES);
        let mut c = Self { notes: [0; MAX_NOTES], len };
        c.notes[..len].copy_from_slice(&notes[..len]);
        c
    }

    fn shifted(mut self, semitones: i8) -> Self {
        self.notes[..self.len].iter_mut().for_each(|n| *n = n.saturating_add_signed(semitones));
        self
    }

    pub fn notes(&self) -> &[u8] {
        &self.notes[..self.len]
    }
}

#[derive(Clone, Debug)]
pub struct Progression {
    harmony: Harmony,
    rng: Rng,
    base: Chord,
    index: usize,
    blocks_left: u64,
    /// The chord that is heard: `base`, moved by `shift` semitones.
    chord: Chord,
    shift: i8,
}

impl Progression {
    pub fn new(harmony: Harmony, shift: i8, mut rng: Rng, blocks_per_second: f32) -> Self {
        let (base, index) = match harmony {
            Harmony::Fixed(notes) | Harmony::OneVoice { start: notes, .. } => (Chord::new(notes), 0),
            Harmony::Walk { chords, .. } => {
                let i = rng.below(chords.len());
                (Chord::new(chords[i]), i)
            }
            Harmony::Loop { chords, .. } => (Chord::new(chords[0]), 0),
        };
        let mut p = Self { harmony, rng, chord: base.shifted(shift), shift, base, index, blocks_left: 0 };
        p.blocks_left = p.hold(blocks_per_second);
        p
    }

    pub fn chord(&self) -> &Chord {
        &self.chord
    }

    fn hold(&mut self, blocks_per_second: f32) -> u64 {
        match self.harmony {
            Harmony::Walk { hold, .. } | Harmony::OneVoice { hold, .. } | Harmony::Loop { hold: Hold::Seconds(hold), .. } => {
                (self.rng.range(hold) * blocks_per_second) as u64
            }
            Harmony::Fixed(_) | Harmony::Loop { hold: Hold::Bars(_), .. } => u64::MAX,
        }
    }

    /// Advance one block. `bar` is the number of a bar that starts now, and
    /// `register` shifts the range that voices may move in. Returns true when
    /// the chord changed.
    pub fn tick(&mut self, blocks_per_second: f32, bar: Option<u64>, register: f32) -> bool {
        let due = match self.harmony {
            Harmony::Loop { hold: Hold::Bars(n), .. } => bar.is_some_and(|b| b > 0 && b.is_multiple_of(n)),
            _ => self.blocks_left == 0,
        };
        if !due {
            self.blocks_left -= 1;
            return false;
        }
        self.blocks_left = self.hold(blocks_per_second);
        let before = self.base;
        match self.harmony {
            Harmony::Fixed(_) => {}
            Harmony::Walk { chords, .. } => {
                // Any chord except the current one.
                let step = 1 + self.rng.below(chords.len().saturating_sub(1));
                self.index = (self.index + step) % chords.len();
                self.base = Chord::new(chords[self.index]);
            }
            Harmony::Loop { chords, substitutes, chance, .. } => {
                self.index = (self.index + 1) % chords.len();
                // The first chord is never replaced, so the loop keeps its anchor.
                let swap = self.rng.chance(chance) && self.index > 0;
                let source = if swap { substitutes.get(self.index).copied() } else { None };
                self.base = Chord::new(source.unwrap_or(chords[self.index]));
            }
            Harmony::OneVoice { scale, range, .. } => self.move_one_voice(scale, range, register as i32),
        }
        self.chord = self.base.shifted(self.shift);
        self.base != before
    }

    fn move_one_voice(&mut self, scale: &[u8], range: (u8, u8), register: i32) {
        let (low, high) = (i32::from(range.0) + register, i32::from(range.1) + register);
        let outside = |n: i32| (low - n).max(n - high).max(0);
        for _ in 0..24 {
            let i = self.rng.below(self.base.len);
            let Some(at) = scale.iter().position(|n| *n == self.base.notes[i]) else { return };
            let to = if self.rng.chance(0.5) { at + 1 } else { at.wrapping_sub(1) };
            let Some(&note) = scale.get(to) else { continue };
            let mut next = self.base;
            next.notes[i] = note;
            let notes = next.notes();
            // Close notes beat roughly, and more so when low. The outer pair
            // avoids thirds, so that no chord asks to resolve.
            let spaced = notes.windows(2).all(|w| w[1] >= w[0] + if w[0] < 57 { 5 } else { 3 });
            let outer = (notes[notes.len() - 1] - notes[0]) % 12;
            let nearer = outside(note.into()) == 0 || outside(note.into()) < outside(self.base.notes[i].into());
            if spaced && !matches!(outer, 3 | 4) && nearer {
                self.base = next;
                return;
            }
        }
    }
}

/// Moves by steps and small leaps, and turns back after a leap.
#[derive(Clone, Debug)]
pub struct Melody {
    at: usize,
    leap: i32,
    recent: [usize; 3],
    replay: usize,
}

impl Melody {
    pub fn new(start: usize) -> Self {
        Self { at: start, leap: 0, recent: [start; 3], replay: 0 }
    }

    /// Next index into a scale of `len` notes.
    pub fn next(&mut self, len: usize, rng: &mut Rng) -> usize {
        if self.replay > 0 {
            self.replay -= 1;
            return self.recent[2 - self.replay];
        }
        if rng.chance(0.125) {
            self.replay = 2;
            return self.recent[0];
        }
        let size = [1, 1, 1, 2, 2, 3][rng.below(6)];
        let up = if self.leap == 0 { rng.chance(0.5) } else { self.leap < 0 };
        let step = if up { size } else { -size };
        let last = len as i32 - 1;
        let mut to = self.at as i32 + step;
        if to < 0 || to > last {
            to = self.at as i32 - step;
        }
        let to = to.clamp(0, last);
        let moved = to - self.at as i32;
        self.leap = if moved.abs() > 1 { moved } else { 0 };
        self.at = to as usize;
        self.recent = [self.recent[1], self.recent[2], self.at];
        self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHORDS: &[&[u8]] = &[&[50, 57], &[52, 57], &[50, 55]];

    #[test]
    fn walk_never_repeats_and_visits_everything() {
        let walk = Harmony::Walk { chords: CHORDS, hold: (1.0, 2.0) };
        let mut p = Progression::new(walk, 0, Rng::new(9), 10.0);
        let mut heard = vec![*p.chord()];
        let mut since = 0;
        for _ in 0..10_000 {
            since += 1;
            if p.tick(10.0, None, 0.0) {
                assert!((10..=21).contains(&since), "held for {since} blocks");
                since = 0;
                heard.push(*p.chord());
            }
        }
        assert!(heard.windows(2).all(|w| w[0] != w[1]));
        assert!(CHORDS.iter().all(|c| heard.contains(&Chord::new(c))));
    }

    #[test]
    fn loops_change_on_bars_and_keep_their_anchor() {
        let harmony = Harmony::Loop { chords: CHORDS, substitutes: &[&[1], &[2], &[3]], chance: 0.5, hold: Hold::Bars(2) };
        let mut p = Progression::new(harmony, 0, Rng::new(1), 10.0);
        let mut swaps = 0;
        for bar in 1..600 {
            assert!(!p.tick(10.0, None, 0.0));
            assert_eq!(p.tick(10.0, Some(bar), 0.0), bar % 2 == 0);
            let at = (bar / 2 % 3) as usize;
            let plain = *p.chord() == Chord::new(CHORDS[at]);
            assert!(plain || (at > 0 && p.chord().notes() == [at as u8 + 1]));
            swaps += usize::from(!plain);
        }
        assert!(swaps > 100);
    }

    #[test]
    fn one_voice_moves_one_step_and_follows_the_register() {
        let scale: Vec<u8> = (40..90).filter(|n| [0, 2, 4, 7, 9].contains(&(n % 12))).collect();
        let harmony = Harmony::OneVoice { start: &[55, 62, 67, 72], scale: scale.leak(), range: (54, 72), hold: (0.1, 0.1) };
        let mut p = Progression::new(harmony, 0, Rng::new(4), 10.0);
        let mut changes = 0;
        for i in 0..20_000 {
            let before = *p.chord();
            let register = if i > 10_000 { 5.0 } else { 0.0 };
            if p.tick(10.0, None, register) {
                changes += 1;
                let moved = before.notes().iter().zip(p.chord().notes()).filter(|(a, b)| a != b).count();
                assert_eq!(moved, 1);
            }
            let notes = p.chord().notes();
            assert!(notes.windows(2).all(|w| w[1] >= w[0] + 3), "{notes:?}");
            assert!(notes[0] >= 57 || notes[1] >= notes[0] + 5, "{notes:?}");
            if i > 12_000 {
                assert!(notes[0] >= 59 && notes[3] <= 77, "{notes:?}");
            }
        }
        assert!(changes > 1_000);
    }

    #[test]
    fn melody_stays_in_the_scale_and_uses_all_of_it() {
        let (mut m, mut rng, mut seen) = (Melody::new(4), Rng::new(6), [false; 9]);
        (0..2_000).for_each(|_| seen[m.next(9, &mut rng)] = true);
        assert_eq!(seen, [true; 9]);
    }
}
