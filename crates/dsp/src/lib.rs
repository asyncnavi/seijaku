//! Signal processing primitives. Nothing here knows about presets, browsers or
//! files. Only the delay-based effects allocate, and only when constructed.

pub mod effects;
pub mod envelope;
pub mod filter;
pub mod mixer;
pub mod modulation;
pub mod noise;
pub mod oscillator;
pub mod rng;

#[cfg(test)]
mod testing;

/// Keep a cutoff where every filter in this crate is stable.
pub fn safe_cutoff(hz: f32, sample_rate: f32) -> f32 {
    if hz.is_finite() { hz.clamp(5.0, sample_rate * 0.45) } else { sample_rate * 0.45 }
}

/// WebAssembly has no flush-to-zero mode, so decaying feedback needs this.
#[inline]
pub(crate) fn flush(x: f32) -> f32 {
    if x.abs() < 1e-18 { 0.0 } else { x }
}
