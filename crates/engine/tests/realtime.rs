//! Guarantees the audio thread depends on.

use engine::{AudioEngine, PRESETS, Preset};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

thread_local!(static ALLOCATIONS: Cell<usize> = const { Cell::new(0) });
struct Counting;
// SAFETY: every call is forwarded unchanged to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static COUNTING: Counting = Counting;

const SR: f32 = 48_000.0;

fn play(engine: &mut AudioEngine, frames: usize, block: usize) -> Vec<[f32; 2]> {
    let (mut l, mut r) = (vec![0.0; block], vec![0.0; block]);
    let mut out = Vec::with_capacity(frames);
    while out.len() < frames {
        let n = block.min(frames - out.len());
        engine.process(&mut l[..n], &mut r[..n]);
        out.extend(l[..n].iter().zip(&r[..n]).map(|(l, r)| [*l, *r]));
    }
    out
}

fn started(preset: usize, seed: u64) -> AudioEngine {
    let mut e = AudioEngine::new(SR, seed);
    e.load_preset(&PRESETS[preset]);
    e
}

fn rms(x: &[[f32; 2]]) -> f32 {
    (x.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum::<f32>() / x.len() as f32 / 2.0).sqrt()
}

#[test]
fn output_does_not_depend_on_block_length() {
    for (p, Preset { id, .. }) in PRESETS.iter().enumerate() {
        let reference = play(&mut started(p, 3), 48_000, 128);
        for block in [1, 7, 128, 441, 4096] {
            assert!(play(&mut started(p, 3), 48_000, block) == reference, "{id} at {block}");
        }
    }
}

#[test]
fn a_seed_fixes_the_session() {
    for (p, Preset { id, .. }) in PRESETS.iter().enumerate() {
        let a = play(&mut started(p, 1), 96_000, 128);
        assert!(a == play(&mut started(p, 1), 96_000, 128), "{id}");
        assert!(a != play(&mut started(p, 2), 96_000, 128), "{id}");
        let mut e = started(p, 9);
        play(&mut e, 5_000 * 32, 128);
        e.reset(1);
        // The limiter still holds 3 ms of the old session.
        assert!(play(&mut e, 96_000, 128)[144..] == a[144..], "{id} after reset");
    }
}

#[test]
fn the_audio_thread_never_allocates() {
    let mut e = started(0, 1);
    let (mut l, mut r) = ([0.0; 128], [0.0; 128]);
    ALLOCATIONS.set(0);
    for i in 0..PRESETS.len() * 4 {
        e.load_preset(&PRESETS[i % PRESETS.len()]);
        e.set_volume(0.5);
        e.set_playing(i % 3 != 0);
        for _ in 0..2_000 {
            e.process(&mut l, &mut r);
        }
        e.reset(i as u64);
    }
    assert_eq!(ALLOCATIONS.get(), 0);
}

#[test]
fn every_preset_is_audible_soon_and_stays_within_range() {
    for (p, Preset { id, .. }) in PRESETS.iter().enumerate() {
        let x = play(&mut started(p, 5), SR as usize * 20, 128);
        assert!(x.iter().flatten().all(|v| v.is_finite() && v.abs() <= 0.85), "{id}");
        assert!(rms(&x[96_000..]) > 0.002, "{id} is almost silent: {}", rms(&x[96_000..]));
    }
}

#[test]
fn works_at_unusual_sample_rates() {
    for rate in [8_000.0, 16_000.0, 44_100.0, 96_000.0, 192_000.0, 0.0, f32::NAN] {
        for p in &PRESETS {
            let mut e = AudioEngine::new(rate, 1);
            e.load_preset(p);
            // Long enough for slow pads to enter.
            let second = if rate > 0.0 { rate as usize } else { SR as usize };
            let x = play(&mut e, second * 4, 128);
            assert!(x.iter().flatten().all(|v| v.is_finite()) && rms(&x[second * 2..]) > 0.001, "{} at {rate}", p.id);
        }
    }
}

#[test]
fn volume_rejects_bad_values_and_scales_output() {
    let mut e = started(0, 1);
    e.set_volume(f32::NAN);
    let full = rms(&play(&mut e, 96_000, 128)[48_000..]);
    e.reset(1);
    e.set_volume(0.5);
    let half = rms(&play(&mut e, 96_000, 128)[48_000..]);
    assert!((half / full - 0.5).abs() < 0.01, "{}", half / full);
    e.set_volume(f32::NEG_INFINITY);
    assert!(rms(&play(&mut e, 96_000, 128)[48_000..]) == 0.0);
}

#[test]
fn stopping_fades_to_silence_and_starting_fades_in() {
    let mut e = started(0, 1);
    play(&mut e, 48_000, 128);
    e.set_playing(false);
    let x = play(&mut e, 48_000, 128);
    assert!(rms(&x[..2_000]) > 0.001 && rms(&x[24_000..]) == 0.0);
    e.set_playing(true);
    let x = play(&mut e, 96_000, 128);
    assert!(rms(&x[..1_000]) < rms(&x[72_000..]) * 0.1);
}

/// Largest bend between neighbouring samples. A click makes it jump.
fn sharpest(x: &[[f32; 2]]) -> f32 {
    x.windows(3).flat_map(|w| [0, 1].map(|c| (w[2][c] - 2.0 * w[1][c] + w[0][c]).abs())).fold(0.0, f32::max)
}

#[test]
fn changing_between_any_neighbours_makes_no_click() {
    let six = SR as usize * 6;
    let alone: Vec<f32> = (0..PRESETS.len()).map(|p| sharpest(&play(&mut started(p, 1), six * 2, 128))).collect();
    for from in 0..PRESETS.len() {
        // 5 shares no factor with 16, so this also crosses categories.
        for to in [(from + 1) % PRESETS.len(), (from + 5) % PRESETS.len()] {
            let mut e = started(from, 1);
            play(&mut e, six, 128);
            e.load_preset(&PRESETS[to]);
            let x = play(&mut e, six, 128);
            let limit = (alone[from] + alone[to]) * 1.25;
            assert!(sharpest(&x) < limit, "{} to {}: {} against {limit}", PRESETS[from].id, PRESETS[to].id, sharpest(&x));
            assert_eq!(e.preset().map(|p| p.id), Some(PRESETS[to].id));
            let quietest = x.chunks(SR as usize).map(rms).fold(f32::MAX, f32::min);
            assert!(quietest > 0.002, "{} to {} has a hole", PRESETS[from].id, PRESETS[to].id);
        }
    }
}
