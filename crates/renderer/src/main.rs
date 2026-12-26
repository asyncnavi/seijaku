//! Render a soundscape to a WAV file, or check soundscapes against their targets.

mod stats;
mod wav;

use seijaku_engine::{AudioEngine, PRESETS, Preset};
use stats::{Report, Stats};
use std::{process::ExitCode, thread};

const USAGE: &str = "\
Render a soundscape to a WAV file:
  cargo run --release -p renderer -- --preset midnight-kernel --duration 60 --output preview.wav

Check soundscapes against docs/soundscapes/targets.json:
  cargo run --release -p renderer -- --check

Options:
  --preset ID       One soundscape. With --check, the default is all of them
  --variation N     Which variation, from 1 (default 1, or every one with --check)
  --duration SECS   Length to render or measure (default 60, or 600 with --check)
  --start SECS      Skip this much of the session first (default 0, or 360 with --check)
  --output FILE     24-bit stereo WAV
  --seed N          Session seed (default 1)
  --sample-rate HZ  Default 48000
  --list            Print the soundscape IDs";

const CHUNK: usize = 1024;

struct Options {
    preset: Option<&'static Preset>,
    variation: Option<usize>,
    duration: f64,
    start: f64,
    output: Option<String>,
    seed: u64,
    sample_rate: f32,
    check: bool,
}

fn parse() -> Result<Option<Options>, String> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>().into_iter();
    let (mut preset, mut duration, mut start, mut output) = (None, None, None, None);
    let mut variation = None;
    let (mut seed, mut sample_rate, mut check) = (1, 48_000.0, false);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        let seconds = |v: String| match v.parse::<f64>() {
            Ok(x) if x.is_finite() && x >= 0.0 => Ok(x),
            _ => Err(format!("{v} is not a valid number of seconds")),
        };
        match flag.as_str() {
            "--preset" => {
                let id = value()?;
                preset = Some(Preset::by_id(&id).ok_or(format!("unknown soundscape {id}. Try --list"))?);
            }
            "--variation" => variation = Some(value()?.parse().ok().filter(|n| *n > 0).ok_or("--variation needs a number from 1")?),
            "--duration" => duration = Some(seconds(value()?)?),
            "--start" => start = Some(seconds(value()?)?),
            "--output" => output = Some(value()?),
            "--seed" => seed = value()?.parse().map_err(|_| "--seed needs a whole number")?,
            "--sample-rate" => {
                sample_rate =
                    value()?.parse().ok().filter(|r| (8_000.0..=384_000.0).contains(r)).ok_or("--sample-rate must be 8000 to 384000")?;
            }
            "--check" => check = true,
            "--list" => {
                PRESETS.iter().for_each(|p| println!("{}", p.id));
                return Ok(None);
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(None);
            }
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    if !check && (preset.is_none() || output.is_none()) {
        return Err(format!("--preset and --output are required\n\n{USAGE}"));
    }
    if let (Some(p), Some(n)) = (preset, variation)
        && n > p.count()
    {
        return Err(format!("{} has {} variation(s)", p.id, p.count()));
    }
    let (default_duration, default_start) = if check { (600.0, 360.0) } else { (60.0, 0.0) };
    Ok(Some(Options {
        preset,
        variation,
        duration: duration.unwrap_or(default_duration),
        start: start.unwrap_or(default_start),
        output,
        seed,
        sample_rate,
        check,
    }))
}

/// Render `start..start + duration` and pass each chunk to `sink`.
fn render(p: &'static Preset, o: &Options, mut sink: impl FnMut(&[f32], &[f32]) -> Result<(), String>) -> Result<(), String> {
    let mut engine = AudioEngine::new(o.sample_rate, o.seed);
    engine.load_preset(p);
    let frames = |s: f64| (s * f64::from(o.sample_rate)) as u64;
    let (skip, end) = (frames(o.start), frames(o.start + o.duration));
    let (mut l, mut r) = ([0.0; CHUNK], [0.0; CHUNK]);
    let mut at = 0;
    while at < end {
        let limit = if at < skip { skip } else { end };
        let n = (limit - at).min(CHUNK as u64) as usize;
        engine.process(&mut l[..n], &mut r[..n]);
        if at >= skip {
            sink(&l[..n], &r[..n])?;
        }
        at += n as u64;
    }
    Ok(())
}

fn measure(p: &'static Preset, o: &Options) -> Report {
    let mut stats = Stats::new(o.sample_rate);
    let result = render(p, o, |l, r| {
        stats.add(l, r);
        Ok(())
    });
    debug_assert!(result.is_ok());
    stats.report()
}

/// Every way in which a report misses its target.
fn misses(r: &Report, target: &serde_json::Value) -> Vec<String> {
    let number = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    let range = |key: &str| (number(&target[key][0]), number(&target[key][1]));
    let mut out = Vec::new();
    let mut need = |name: &str, x: f64, (lo, hi): (f64, f64)| {
        if !(x >= lo && x <= hi) {
            out.push(format!("{name} {x:.2} is outside {lo} to {hi}"));
        }
    };
    need("loudness", r.lufs, (-24.0, -22.0));
    need("true peak", r.true_peak_db, (-60.0, -1.0));
    need("low share", r.low_share, (0.0, number(&target["low"])));
    need("centroid", r.centroid, range("cent"));
    need("correlation", r.correlation, range("corr"));
    need("onsets", r.onsets_per_minute, range("onsets"));
    need("loudness spread", r.swing, (0.0, number(&target["swing"])));
    need("DC offset", r.dc, (0.0, 0.001));
    need("bad samples", r.bad_samples as f64, (0.0, 0.0));
    out
}

/// The smallest allowed distance between two soundscapes, or two variations of
/// one. A new seed alone gave 0.1 to 2.8, which was too small to notice in use.
const CLEAR: f64 = 3.0;

/// How different two soundscapes sound, as a sum of simple measured differences.
fn distance(a: &Report, b: &Report) -> f64 {
    let bands = a.bands.iter().zip(b.bands).map(|(x, y)| (x - y).clamp(-20.0, 20.0).powi(2)).sum::<f64>() / a.bands.len() as f64;
    let onsets = ((a.onsets_per_minute + 1.0) / (b.onsets_per_minute + 1.0)).log2().abs();
    bands.sqrt() + onsets + (a.correlation - b.correlation).abs() * 4.0 + (a.swing - b.swing).abs() + (a.tonal - b.tonal).abs() * 6.0
}

fn check(o: &Options) -> Result<bool, String> {
    const TARGETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/soundscapes/targets.json");
    let text = std::fs::read_to_string(TARGETS).map_err(|e| format!("{TARGETS}: {e}"))?;
    let targets: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let chosen: Vec<(usize, &'static Preset)> = PRESETS
        .iter()
        .filter(|p| o.preset.is_none_or(|c| c.id == p.id))
        .flat_map(|p| (0..p.count()).map(move |n| (n + 1, p.variation(n))))
        .filter(|(n, _)| o.variation.is_none_or(|v| v == *n))
        .collect();
    let workers = thread::available_parallelism().map_or(2, |n| (n.get() / 2).max(1));
    let mut reports = Vec::new();
    for group in chosen.chunks(workers) {
        reports.extend(thread::scope(|s| {
            let jobs: Vec<_> = group.iter().map(|&(n, p)| s.spawn(move || (n, p, measure(p, o)))).collect();
            jobs.into_iter().map(|j| j.join().expect("a render thread panicked")).collect::<Vec<_>>()
        }));
    }
    let mut ok = true;
    println!(
        "{:19} {:>6} {:>6} {:>5} {:>6} {:>5} {:>6} {:>5} {:>6} {:>5}",
        "soundscape", "LUFS", "peak", "low", "centre", "corr", "ons/m", "swing", "creep", "tonal"
    );
    for (n, p, r) in &reports {
        println!(
            "{:19} {:6.1} {:6.1} {:4.0}% {:6.0} {:5.2} {:6.1} {:5.2} {:6.2} {:5.2}",
            format!("{} {n}", p.id),
            r.lufs,
            r.true_peak_db,
            r.low_share * 100.0,
            r.centroid,
            r.correlation,
            r.onsets_per_minute,
            r.swing,
            r.creep,
            r.tonal
        );
        let missed = misses(r, &targets[p.id]);
        ok &= missed.is_empty();
        missed.iter().for_each(|m| println!("    MISS {m}"));
    }
    let (mut between, mut within) = (Vec::new(), Vec::new());
    for (i, (n, p, a)) in reports.iter().enumerate() {
        for (m, q, b) in &reports[i + 1..] {
            let pairs = if p.id == q.id { &mut within } else { &mut between };
            pairs.push((distance(a, b), format!("{} {n} / {} {m}", p.id, q.id)));
        }
    }
    for (what, mut pairs) in [("soundscapes", between), ("variations of one soundscape", within)] {
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        ok &= pairs.iter().all(|(d, _)| *d >= CLEAR);
        if !pairs.is_empty() {
            println!("\nMost similar {what} (at least {CLEAR:.1} is required):");
        }
        pairs.iter().take(6).for_each(|(d, names)| println!("  {d:.1}  {names}"));
    }
    Ok(ok)
}

fn run() -> Result<bool, String> {
    let Some(o) = parse()? else { return Ok(true) };
    if o.check {
        return check(&o);
    }
    let (Some(p), Some(path)) = (o.preset, &o.output) else { return Err(USAGE.into()) };
    let mut stats = Stats::new(o.sample_rate);
    let mut file = wav::Writer::create(path, o.sample_rate as u32).map_err(|e| format!("{path}: {e}"))?;
    render(p.variation(o.variation.unwrap_or(1) - 1), &o, |l, r| {
        stats.add(l, r);
        file.write(l, r).map_err(|e| format!("{path}: {e}"))
    })?;
    file.finish().map_err(|e| format!("{path}: {e}"))?;
    let r = stats.report();
    println!("{path}: {} for {} s from {} s, {:.1} LUFS, peak {:.1} dBTP", p.id, o.duration, o.start, r.lufs, r.true_peak_db);
    Ok(true)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
