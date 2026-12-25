//! Soundscapes built from the `dsp` crate. Runs anywhere: no browser, file or
//! clock access.

mod bed;
mod catalogue;
mod composition;
mod engine;
mod evolution;
mod notes;
mod pad;
pub mod preset;
mod scene;
mod sequencer;

pub use preset::{PRESETS, Preset};
pub use engine::AudioEngine;

/// Samples per control update. Fixed, so output never depends on the host's
/// block length.
pub(crate) const BLOCK: usize = 32;
pub(crate) type Stereo = [f32; 2];
