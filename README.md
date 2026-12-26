# Seijaku 静寂

Sound for the code you haven't written yet.

Seijaku (静寂) is a Japanese word meaning silence and stillness. The project
explores how sound, silence and concentration relate. A Rust engine, compiled to
WebAssembly, makes every sample in your browser while you listen. There are no
recordings, no accounts and no server.

After one visit it also opens and plays without a network, and you can install it
as an app:

- Chrome or Edge: Install app, at the bottom of the page.
- Safari on a Mac: File, then Add to Dock.
- iPhone or iPad: Share, then Add to Home Screen.

It has 16 soundscapes: four each for deep work, debugging, reading and creative
coding.

## What to expect from it

Steady sound can cover nearby voices, and many people enjoy it. We found no study
showing that it makes programmers write better code, and silence is often as
good. So the app has a fifth mode, Silence, which switches the engine off. The
[literature review](docs/research/00-literature-review.md) covers 115 sources and
says where the evidence is weak.

## Run it

You need:

| Tool | Version | Install |
|---|---|---|
| Node.js | 22 or later | [nodejs.org](https://nodejs.org) |
| pnpm | 12 | `npm install -g pnpm` |
| Rust | 1.90 or later | [rustup.rs](https://rustup.rs) |
| WebAssembly target | | `rustup target add wasm32-unknown-unknown` |
| wasm-pack | 0.15 | `cargo install wasm-pack` |

Then:

```sh
pnpm install
pnpm dev
```

Open the address that it prints. A change to a `.rs` file rebuilds the engine and
reloads the page.

## Commands

| Command | What it does |
|---|---|
| `pnpm dev` | Builds the engine and starts the development server |
| `pnpm build` | Builds the site into `apps/web/dist` |
| `pnpm build:wasm` | Builds only the engine |
| `pnpm test` | Runs every test. The first time, run `pnpm exec playwright install` |
| `pnpm test:rust` | Runs only the Rust tests |
| `pnpm check:sound` | Measures all soundscapes against their targets |

To write a soundscape to a WAV file:

```sh
cargo run --release -p renderer -- --preset midnight-kernel --duration 60 --output preview.wav
```

Some soundscapes take over a minute to unfold. Add `--start 360` to begin six
minutes in. `--list` prints the names.

## How it fits together

```text
React page ── audio controller ── AudioWorklet ── WebAssembly ── engine ── dsp
```

| Folder | Holds |
|---|---|
| `crates/dsp` | Oscillators, noise, filters, envelopes and effects |
| `crates/engine` | The soundscapes, and the code that composes and mixes them |
| `crates/wasm` | Browser bindings |
| `crates/renderer` | WAV output and sound measurements |
| `packages/audio-controller` | Starts, stops and talks to the engine |
| `packages/presets` | Names and descriptions |
| `apps/web` | The page |

The design started from the research. The research led to
[16 specifications](docs/soundscapes/README.md), those led to a
[list of DSP parts](docs/soundscapes/dsp-matrix.md), and that led to the
[engine](docs/architecture/engine.md). [Benchmarks](docs/benchmarks.md) lists
what we measured and what we could not.

## Change a soundscape

1. Edit its specification in `tools/soundscapes/specs.py`, then run
   `python3 tools/soundscapes/build.py`.
2. Edit its values in `crates/engine/src/catalogue.rs`.
3. Run `pnpm check:sound`. If the loudness is off, change `gain_db`.
4. Listen to it for a long time. The measurements cannot tell you whether it is
   pleasant.

## Deploy

The site is static files. Build it, then upload the folder to Cloudflare Pages:

```sh
pnpm build
pnpm dlx wrangler pages deploy apps/web/dist
```

The site is at <https://seijaku.space>.

To deploy the static files to Cloudflare Workers, log in with `npx wrangler login`,
then run `pnpm build` and `npx wrangler deploy`. `wrangler.jsonc` holds the
settings.

Cloudflare can also build from GitHub, with the build command `pnpm run build` and
the deploy command `npx wrangler deploy`. The build then installs Rust and
wasm-pack by itself.

The page must be served over HTTPS, because browsers allow an AudioWorklet only
there or on localhost.

## Licence

[MIT](LICENSE)
