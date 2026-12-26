//! Guarantees the audio thread depends on.

use seijaku_engine::{AudioEngine, PRESETS, Preset};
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

fn paused(preset: usize, seed: u64) -> AudioEngine {
    let mut e = AudioEngine::new(SR, seed);
    e.silence();
    e.load_preset(&PRESETS[preset]);
    e
}

fn resumed(mut e: AudioEngine) -> Vec<[f32; 2]> {
    e.set_playing(true);
    play(&mut e, 96_000, 128)
}

fn every_variation() -> impl Iterator<Item = (&'static Preset, usize)> {
    PRESETS.iter().flat_map(|p| (0..p.count()).map(move |n| (p, n)))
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

        // A reset while paused gives the same session as a new engine.
        let mut e = started(p, 9);
        play(&mut e, 48_000, 128);
        e.set_playing(false);
        play(&mut e, 48_000, 128);
        e.reset(1);
        assert!(resumed(e) == resumed(paused(p, 1)), "{id} after reset");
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
        e.load_preset(PRESETS[i % PRESETS.len()].variation(i % 3));
        for _ in 0..2_000 {
            e.process(&mut l, &mut r);
        }
        e.reset(i as u64);
    }
    assert_eq!(ALLOCATIONS.get(), 0);
}

#[test]
fn every_preset_is_audible_soon_and_stays_within_range() {
    for (p, n) in every_variation() {
        let id = p.id;
        let mut e = AudioEngine::new(SR, 5);
        e.load_preset(p.variation(n));
        let x = play(&mut e, SR as usize * 20, 128);
        assert!(x.iter().flatten().all(|v| v.is_finite() && v.abs() <= 0.85), "{id} {n}");
        assert!(rms(&x[96_000..]) > 0.002, "{id} {n} is almost silent: {}", rms(&x[96_000..]));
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
    let mut e = started(0, 1);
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

#[test]
fn a_new_session_makes_no_click_or_hole() {
    for (p, Preset { id, .. }) in PRESETS.iter().enumerate() {
        let mut e = started(p, 1);
        let before = play(&mut e, SR as usize * 12, 128);
        e.reset(2);
        let after = play(&mut e, SR as usize * 6, 128);
        assert!(sharpest(&after) < sharpest(&before) * 2.5, "{id}: {} after {}", sharpest(&after), sharpest(&before));
        let quietest = after.chunks(SR as usize / 2).map(rms).fold(f32::MAX, f32::min);
        assert!(quietest > 0.002, "{id} has a hole: {quietest}");
        assert!(after != play(&mut started(p, 1), SR as usize * 18, 128)[SR as usize * 12..], "{id} did not change");
    }
}

#[test]
fn a_choice_made_while_paused_is_heard_at_once() {
    let mut e = started(4, 1);
    play(&mut e, 48_000, 128);
    e.set_playing(false);
    play(&mut e, 48_000, 128);
    e.load_preset(&PRESETS[0]);
    e.load_preset(&PRESETS[10]);
    assert!(resumed(e) == resumed(paused(10, 1)));
}

#[test]
fn stopping_and_returning_makes_no_click() {
    for (p, Preset { id, .. }) in PRESETS.iter().enumerate() {
        let mut e = started(p, 1);
        let before = sharpest(&play(&mut e, SR as usize * 12, 128));
        for next in [p, (p + 5) % PRESETS.len()] {
            let alone = sharpest(&play(&mut started(next, 1), SR as usize * 12, 128));
            e.set_playing(false);
            let fade = sharpest(&play(&mut e, SR as usize, 128));
            e.load_preset(&PRESETS[next]);
            e.set_playing(true);
            let back = sharpest(&play(&mut e, SR as usize * 4, 128));
            assert!(fade < before * 1.5 && back < before.max(alone) * 1.5, "{id}: {fade} and {back} against {before} and {alone}");
        }
    }
}

#[test]
fn the_latest_choice_is_heard_soon_and_alone() {
    let second = SR as usize;
    let mut e = started(12, 1);
    play(&mut e, second * 8, 128);
    // Browsing: three more choices, half a second apart.
    for next in [13, 9, 5] {
        e.load_preset(&PRESETS[next]);
        play(&mut e, second / 2, 128);
    }
    assert_eq!(e.preset().map(|p| p.id), Some(PRESETS[5].id));
    let x = play(&mut e, second * 3, 128);
    // The session of the last choice started within half a second of the click.
    let alone = play(&mut started(5, 1), second * 4, 128);
    let from = second * 3 / 2;
    let same = |lag: usize| x[from..from + 500].iter().zip(&alone[from + lag..]).all(|(a, b)| (a[0] - b[0]).abs() < 1e-5);
    assert!((0..second / 2).any(same), "something else is still playing");
}

#[test]
fn the_next_variation_is_heard_at_once_and_in_full() {
    let second = SR as usize;
    for (p, n) in every_variation().filter(|(p, _)| p.count() > 1) {
        let id = p.id;
        let next = p.variation((n + 1) % p.count());
        let mut e = AudioEngine::new(SR, 1);
        e.load_preset(p.variation(n));
        let before = sharpest(&play(&mut e, second * 8, 128));
        e.load_preset(next);
        let x = play(&mut e, second * 8, 128);
        let settled = play(&mut e, second * 30, 128);
        let after = sharpest(&settled);
        assert!(sharpest(&x) < (before + after) * 1.5, "{id} {n} clicks: {} between {before} and {after}", sharpest(&x));
        // Entrances take up to 90 seconds. A change must not play them again.
        let (soon, later) = (rms(&x[second * 2..]), rms(&settled[second * 20..]));
        assert!((soon / later).log2().abs() < 0.8, "{id} {n}: {soon} soon after the change and {later} later");
    }
}

#[test]
fn choosing_the_same_variation_again_changes_nothing() {
    let p = PRESETS.iter().find(|p| p.count() > 1).unwrap();
    let mut e = AudioEngine::new(SR, 1);
    e.load_preset(p.variation(1));
    let mut same = AudioEngine::new(SR, 1);
    same.load_preset(p.variation(1));
    play(&mut e, 48_000, 128);
    play(&mut same, 48_000, 128);
    e.load_preset(p.variation(1));
    assert!(play(&mut e, 96_000, 128) == play(&mut same, 96_000, 128));
}
