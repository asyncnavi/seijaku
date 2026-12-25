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

`node tools/benchmark.mjs --compare` renders 40 seconds of every soundscape both
ways. The difference is at most -114 dB relative to the signal, so measurements
from the native renderer also hold for the browser.

## Long sessions

`renderer --check --start 0 --duration 5400` renders 90 minutes of every
soundscape natively, faster than real time, and compares it with the targets.

- No invalid samples, and no peak above -5.4 dBTP.
- Loudness stayed between -23.5 and -22.7 LUFS.
- 15 of 16 met every target. Tape Loom had 3.9 detected note starts per minute
  against a limit of 3. It meets the limit in the standard ten-minute check. The
  cause is probably its second chord: with other notes there it had 0.7.
- Long Horizon varies most between seeds, so we ran four. One of them had 36% of
  its energy below 200 Hz against a limit of 35%. The others met every target.

## Not measured

- Missed deadlines in Firefox and Safari. They do not expose a counter.
- A 90-minute session in real time in a browser. The 90-minute figures above come
  from the native renderer.
- Phones, Windows, Bluetooth output and battery use.
- Whether it sounds good. Only listeners can answer that.
