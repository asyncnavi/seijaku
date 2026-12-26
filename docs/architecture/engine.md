# Engine architecture

This design follows from the [DSP matrix](../soundscapes/dsp-matrix.md), which
follows from the 16 specifications, which follow from the
[research](../research/00-literature-review.md).

## From 30 primitives to seven building blocks

| Block | Covers these primitives | Used by |
|---|---|---|
| **Bed**: tilted noise, high-pass, low-pass, drift. Up to three separate wind layers have a moving band, and may follow the first | tilt noise, biquad, svf, drift | 13 |
| **Pad**: up to five notes, in ten slots so that old and new chords can overlap | sine, triangle, saw and additive oscillators, envelope, drift, chord walk, voice-leading walk, chord loop | 8 |
| **Notes**: a fixed pool of decaying voices | modal, electric piano, sine, saw, square, kick, noise hit | 5 |
| **Drops**: up to two dense clouds of tiny resonators. Near drops fall in pitch and splash | drop cloud | 1 |
| **Score**: decides when notes happen | beat clock, step sequencer, arpeggiator, motif mutation, Poisson scheduler, melody walk | 5 |
| **Space**: chorus, reverb, delay, tremolo | chorus, reverb, delay, tremolo | 10 |
| **Arc**: up to three slow lanes over the session | arc | 13 |

Every soundscape is a constant `Preset` value that configures these blocks.
There are no plugins, no dynamic graph and no trait objects.

## Data shape

```text
Preset (const data)
 ├─ beds: up to 3 Bed         wind: up to 3 Wind     drops: up to 2 Drops
 ├─ hum: up to 3 steady tones, as frequency and level
 ├─ harmony: Harmony          Fixed | Walk | OneVoice | Loop
 ├─ pad: Option<Pad>          plays the current chord
 ├─ score: Score              None | Pulse | Groove | Arp | Motifs | Bells
 ├─ space: Space              chorus, reverb, delay, tremolo
 ├─ weather: Sway             moves noise and drops together
 ├─ shift: semitones          moves the harmony and the score
 ├─ variations: [Preset]      complete alternatives, picked by the listener
 ├─ evolution: up to 3 Lane   target, shape, depth
 └─ gain_db                   calibrated so that all presets match in loudness
```

The types are in `preset.rs` and the 16 values are in `catalogue.rs`.

`Score` is an enum, so a soundscape cannot have two conflicting schedulers.

An evolution lane (`Arc` in the matrix) moves one parameter over minutes. It is driven by a whole-sample
counter. There are four shapes:

| Shape | Behaviour | After 90 minutes |
|---|---|---|
| `Wander` | Smooth random movement around the start value | Continues |
| `Hill` | Rises to a peak and returns | Stays at the start value |
| `Ease` | Moves once to a new value | Holds the new value |
| `Dips` | Fades down for a while at regular intervals | Continues |

No soundscape ends or restarts by itself.

## Ownership

```text
AudioEngine                owns everything, no Rc, no locks, no globals
 ├─ scenes: [Scene; 2]     both allocated once in new()
 │   └─ Scene              owns its beds, pad, notes, drops, score, reverb and delay
 ├─ crossfade              which scene is audible
 ├─ volume                 smoothed
 └─ limiter                shared by the mix
```

`process(&mut self, left, right)` borrows the engine mutably for one block. The
borrow checker therefore guarantees that nothing changes a preset in the middle
of a block. All buffers are created in `new()`. `load_preset` only rewrites
values in place, so it is safe to call on the audio thread.

## Decisions

| Decision | Reason |
|---|---|
| Every cutoff is clamped below 45 percent of the sample rate | Some Bluetooth devices run at low rates, where a high cutoff would make a filter unstable |
| Composition uses integers and the generator only | `sin` and `exp` differ slightly between native and WASM, and must not change which note is chosen |
| Two scenes with a crossfade | R3 forbids abrupt change. It takes 1.5 s with a short overlap, so that two rhythms hardly mix. A request during a crossfade speeds it up, and the latest one wins. While paused, a new choice loads at once |
| A [variation](../soundscapes/variations.md) is a whole `Preset` | It can change anything, and `renderer --check` treats it like a soundscape. Changing it keeps the age of the session, so entrances do not play again |
| Parameters update every 32 samples on an internal counter | Output is then identical for every host block length |
| One seeded generator per scene, split by purpose | The same seed gives the same session. Adding a noise sample does not change the melody |
| Phase is a 32-bit integer that wraps once per cycle, and time is counted in whole samples | A growing `f32` time value loses precision within a 90-minute session |
| Biquad state is `f64` | Low cutoffs lose precision in `f32` |
| Tiny values in feedback paths are flushed to zero | WebAssembly has no flush-to-zero mode, and denormals can be slow |
| One tilt filter makes every noise colour | A row of one-pole sections gives any slope, including the -8 dB per octave that Steady State needs |
| Sawtooth and square use two-sample PolyBLEP | Reported clean to 2135 Hz at 44.1 kHz [valimaki-2012]. Our highest is 784 Hz |
| Triangle is not corrected | Its harmonics fall 12 dB per octave, and the highest fundamental is 330 Hz |
| The electric piano uses phase modulation | One extra sine per note gives a tone that brightens with touch, at little cost |
| Chorus is kept light, and a second saw can be quieter | In Tape Loom, strong chorus or two equal saws made held notes swell like new events |
| Detuning is identical in both ears | Different tuning per ear would create binaural beats by accident (R7) |

## Left out on purpose

| Not built | Why |
|---|---|
| Binaural and isochronic generators | R7 |
| Granular synthesis, wavetables, samples | No specification needs them |
| General compressor | Layers are level-matched by design. The limiter is the only dynamics stage |
| Modulation matrix, plugin graph, MIDI | No specification needs them |
| Adaptation to typing or activity | Adaptive music raised tension in one study [plut-2019], and it would need monitoring |

## Memory and real time

- Two reverbs of eight delay lines and two stereo delays dominate memory. The
  estimate is under 1 MB at 48 kHz. The benchmark records the measured figure.
- WASM memory is allocated in `new()`. The hot path never allocates, locks, logs
  or formats text. A test counts allocations in `process` and `load_preset`.
- The budget at 48 kHz is 2.67 ms for 128 samples. The goal is under 5 percent of
  that on a laptop.

## Browser boundary

```text
React ── AudioController (TypeScript) ── MessagePort ── Worklet ── wasm crate ── engine ── dsp
```

- The controller compiles the module and passes it to the worklet.
- One WASM call is made per audio block. The worklet copies two channels out of
  WASM memory, because the browser owns the output buffers.
- The seed crosses as two 32-bit halves. A soundscape and its variation cross as
  two numbers in one message, so there is only one crossfade.
- Rust owns preset sound. TypeScript owns names and descriptions. A test checks
  that the IDs and the number of variations match.
- The [spike notes](wasm-worklet-findings.md) list the browser limits behind this.

## Crates

| Crate | Depends on | Holds |
|---|---|---|
| `seijaku-dsp` | nothing | Oscillators, noise, filters, envelopes, drift, effects, mixing |
| `seijaku-engine` | `seijaku-dsp` | Presets, composition, sequencing, scenes |
| `seijaku-wasm` | `seijaku-engine`, `wasm-bindgen` | Bindings only |
| `renderer` | `seijaku-engine` | Command line WAV output and statistics |
