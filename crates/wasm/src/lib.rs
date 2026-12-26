//! Browser bindings. This crate only moves data across the boundary.

use seijaku_engine::{AudioEngine, PRESETS};
use wasm_bindgen::prelude::*;

/// Largest block that `process` accepts. The caller splits longer ones.
const MAX_FRAMES: usize = 4096;

/// The engine and the two buffers that JavaScript reads.
#[wasm_bindgen]
pub struct Player {
    engine: AudioEngine,
    left: Vec<f32>,
    right: Vec<f32>,
}

fn join(high: u32, low: u32) -> u64 {
    (u64::from(high) << 32) | u64::from(low)
}

#[wasm_bindgen]
impl Player {
    /// Allocates all memory. Silent until `set_playing(true)`.
    #[wasm_bindgen(constructor)]
    pub fn new(sample_rate: f32, seed_high: u32, seed_low: u32) -> Self {
        let mut engine = AudioEngine::new(sample_rate, join(seed_high, seed_low));
        engine.silence();
        Self { engine, left: vec![0.0; MAX_FRAMES], right: vec![0.0; MAX_FRAMES] }
    }

    pub fn max_frames() -> usize {
        MAX_FRAMES
    }

    pub fn preset_count() -> usize {
        PRESETS.len()
    }

    /// Allocates a string, so call it during setup and not while playing.
    pub fn preset_id(index: usize) -> Option<String> {
        PRESETS.get(index).map(|p| p.id.to_owned())
    }

    pub fn variation_count(index: usize) -> usize {
        PRESETS.get(index).map_or(0, |p| p.count())
    }

    /// Crossfade to a preset. `variation` counts from 0. An unknown index is ignored.
    pub fn load_preset(&mut self, index: usize, variation: usize) {
        if let Some(preset) = PRESETS.get(index) {
            self.engine.load_preset(preset.variation(variation));
        }
    }

    /// Render up to `max_frames` into the buffers at `left` and `right`.
    pub fn process(&mut self, frames: usize) {
        let n = frames.min(MAX_FRAMES);
        self.engine.process(&mut self.left[..n], &mut self.right[..n]);
    }

    pub fn left(&self) -> *const f32 {
        self.left.as_ptr()
    }

    pub fn right(&self) -> *const f32 {
        self.right.as_ptr()
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.engine.set_volume(volume);
    }

    pub fn set_playing(&mut self, playing: bool) {
        self.engine.set_playing(playing);
    }

    pub fn reset(&mut self, seed_high: u32, seed_low: u32) {
        self.engine.reset(join(seed_high, seed_low));
    }
}
