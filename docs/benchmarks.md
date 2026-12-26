# Benchmarks

Measured on 2026-12-25 on an Apple M5 laptop that was also doing other light work
(load average 3 to 5). These are single-machine figures. They make no claim about
phones or slow laptops, and compare nothing with other software.

Run them again with:

```sh
pnpm build
cargo build --release -p renderer
node tools/benchmark.mjs
node tools/benchmark.mjs --compare
node tools/benchmark-browser.mjs 10
```

## Download size

| File | Size | Gzipped |
|---|---|---|
| Engine (WASM) with all 16 soundscapes | 124 kB | 53 kB |

## Start-up

Seven starts, each in a new browser profile, in headless Chromium 161 from a local
server. Network time is therefore close to zero.

| From the click until | Median | Range |
|---|---|---|
| The page says it is playing | 20 ms | 15 to 136 ms |
| The first sound leaves the engine | 33 ms | 31 to 141 ms |

The slowest was more than four times the median. We did not look for the cause.
The first figure excludes the delay of the audio device, about 68 ms on average.

## Processing time

The engine runs in Node with blocks of 128 frames at 48 kHz, which leaves 2667 µs
per block. Each figure is the median of five runs of 2250 blocks, taken three
minutes into the session.

| Soundscape | Mean per block | Range of runs | 99.9th percentile | Slowest | Share of budget |
|---|---|---|---|---|---|
| Side Project (heaviest) | 33.9 µs | 27.6 to 34.4 | 48 µs | 67 µs | 1.27% |
| Paper Prototype | 22.4 µs | 22.3 to 25.7 | 39 µs | 53 µs | 0.84% |
| Hot Reload | 18.6 µs | 18.4 to 19.5 | 32 µs | 38 µs | 0.70% |
| Midnight Kernel | 13.2 µs | 13.1 to 13.4 | 29 µs | 63 µs | 0.49% |
| Steady State (lightest) | 6.9 µs | 6.9 to 7.1 | 22 µs | 53 µs | 0.26% |

None of the 180,000 blocks went over the budget. The slowest single block took
109 µs. A crossfade runs two soundscapes, so it costs up to the sum of both.
WASM in Node and in Chromium share the V8 compiler, but Firefox and Safari may
differ.

Four soundscapes were redesigned on 2026-12-26, and one new run of the same script
gave these figures. The machine was again in light use, and no block went over the
budget. The ranges overlap for Side Project, so read the table above and this one
as similar. The engine file is now 134 kB, or 57 kB gzipped.

| Soundscape | Mean per block | Range of runs | Share of budget |
|---|---|---|---|
| Side Project | 40.0 µs | 32.0 to 47.0 | 1.50% |
| Rain on Slate | 26.6 µs | 25.4 to 27.7 | 1.00% |
| Tape Loom | 23.7 µs | 20.7 to 26.5 | 0.89% |
| Idle Loop | 22.6 µs | 22.5 to 22.8 | 0.85% |

Later that day eight soundscapes had three variations each, and the script now
times all 32 versions. This run was on Node 26 with nothing else busy, so its times
are lower than those above and the two cannot be compared.

| Version | Mean per block | Range of runs | Share of budget |
|---|---|---|---|
| Side Project 2 (heaviest) | 22.8 µs | 21.6 to 27.3 | 0.85% |
| Paper Prototype 3 | 21.7 µs | 17.8 to 22.4 | 0.81% |
| Hot Reload 3 | 17.2 µs | 17.0 to 17.5 | 0.64% |
| Midnight Kernel 3 | 10.5 µs | 10.4 to 10.9 | 0.39% |
| Steady State (lightest) | 3.6 µs | 3.6 to 3.6 | 0.14% |

No block of 360,000 went over the budget, and the slowest took 104 µs. In one of
two earlier runs, two blocks of Tape Loom 1 did, at up to 5.8 ms, while its neighbours
also stalled. It did not happen again, so we think that the system paused the script.
The engine file is 142 kB, or 60 kB gzipped.

## CPU, memory and missed deadlines

Hot Reload in headless Chromium, playing for ten minutes while the machine also
rendered other audio:

| Measure | Result |
|---|---|
| CPU, all browser processes, page open and silent | 0.1% of one core |
| CPU, all browser processes, playing | 1.7% of one core |
| Late audio (`playbackStats.underrunEvents`) | 0 in 602 seconds |
| JavaScript heap | 9.5 MiB |
| WASM memory | about 1 MiB per engine, from 16 MiB for 16 engines |

A second run of 30 seconds used 2.4% of one core. This is one run of each length,
so read the CPU figures as rough. They were taken before the last changes to
chords, which add no work.

## Browser output against native output

`node tools/benchmark.mjs --compare` renders 40 seconds of every version both
ways. The difference is at most -70 dB relative to the signal (Idle Loop 3), so measurements
from the native renderer also hold for the browser.

## Long sessions

`renderer --check --start 0 --duration 5400` renders 90 minutes of every
soundscape natively, faster than real time, and compares it with the targets.

- No invalid samples, and no peak above -5.4 dBTP.
- Loudness stayed between -23.5 and -22.7 LUFS.
- All 16 met every target with the default seed. Tape Loom was measured again
  after one of its chords changed, and the others were not affected.
- The four redesigned soundscapes met every target again over 90 minutes, and
  with twelve seeds each over ten minutes.
- All 24 versions of the soundscapes with variations met every target over 90
  minutes, from -23.5 to -22.5 LUFS and with no peak above -5.6 dBTP. They also met
  them over ten minutes with at least five seeds each.
- Long Horizon varies most between seeds, so we ran four. One of them had 36% of
  its energy below 200 Hz against a limit of 35%. The others met every target.

## Not measured

- Missed deadlines in Firefox and Safari. They do not expose a counter.
- A 90-minute session in real time in a browser. The 90-minute figures above come
  from the native renderer.
- Phones, Windows, Bluetooth output and battery use.
- Whether it sounds good. Only listeners can answer that.
