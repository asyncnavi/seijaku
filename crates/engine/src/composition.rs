//! Chooses chords. Works in whole note numbers and block counts, so the result
//! is identical on every platform.

use crate::preset::Harmony;
use dsp::rng::Rng;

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

    pub fn notes(&self) -> &[u8] {
        &self.notes[..self.len]
    }
}

#[derive(Clone, Debug)]
pub struct Progression {
    harmony: Harmony,
    rng: Rng,
    chord: Chord,
    index: usize,
    blocks_left: u64,
}

impl Progression {
    pub fn new(harmony: Harmony, mut rng: Rng, blocks_per_second: f32) -> Self {
        let (chord, index) = match harmony {
            Harmony::Walk { chords, .. } => {
                let i = rng.below(chords.len());
                (Chord::new(chords[i]), i)
            }
        };
        let mut p = Self { harmony, rng, chord, index, blocks_left: 0 };
        p.blocks_left = p.hold(blocks_per_second);
        p
    }

    pub fn chord(&self) -> &Chord {
        &self.chord
    }

    fn hold(&mut self, blocks_per_second: f32) -> u64 {
        let Harmony::Walk { hold, .. } = self.harmony;
        (self.rng.range(hold) * blocks_per_second) as u64
    }

    /// Advance one block. Returns true when the chord changed.
    pub fn tick(&mut self, blocks_per_second: f32) -> bool {
        if self.blocks_left > 0 {
            self.blocks_left -= 1;
            return false;
        }
        self.blocks_left = self.hold(blocks_per_second);
        let before = self.chord;
        match self.harmony {
            Harmony::Walk { chords, .. } => {
                // Any chord except the current one.
                let step = 1 + self.rng.below(chords.len().saturating_sub(1));
                self.index = (self.index + step) % chords.len();
                self.chord = Chord::new(chords[self.index]);
            }
        }
        self.chord != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHORDS: &[&[u8]] = &[&[50, 57], &[52, 57], &[50, 55]];

    #[test]
    fn walk_never_repeats_and_visits_everything() {
        let walk = Harmony::Walk { chords: CHORDS, hold: (1.0, 2.0) };
        let mut p = Progression::new(walk, Rng::new(9), 10.0);
        let mut heard = vec![*p.chord()];
        let mut since = 0;
        for _ in 0..10_000 {
            since += 1;
            if p.tick(10.0) {
                assert!((10..=21).contains(&since), "held for {since} blocks");
                since = 0;
                heard.push(*p.chord());
            }
        }
        assert!(heard.windows(2).all(|w| w[0] != w[1]));
        assert!(CHORDS.iter().all(|c| heard.contains(&Chord::new(c))));
    }
}
