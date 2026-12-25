# Rain on Slate

Preset ID: `rain-on-slate`. Category: Reading.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Rain on Slate

## 2. Target activity

Documentation in a noisy place.

## 3. Intended listener experience

Even rain on a roof, with no storm in it.

## 4. Acoustic design rationale

Rain covers the mid and high range where speech consonants sit. It is dense enough that no single drop stands out.

## 5. Scientific evidence and limitations

[E] Nature sound over headphones reduced the harm of a background voice [jahncke-2016]. [E] A single deviant sound lengthened fixations during reading [vasilev-2019], so drops must fuse. [E] Water can be built from independent band-pass events [mcdermott-2011]. Limits: water sounds were rated worse than steady noise in one office [hongisto-2017].

## 6. Sound layers

- Wash: broad noise
- Drops: hundreds of tiny resonant events per second
- Roof: a low, soft band

## 7. Oscillator types

Short decaying sine per drop.

## 8. Noise characteristics

Wash at -2 dB per octave with the top rolled off.

## 9. Frequency ranges

Wash 300 Hz to 7 kHz. Drops 900 Hz to 4.5 kHz. Roof 150 to 500 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

None. Drop pitch is continuous, not tuned.

## 12. Rhythmic complexity

A random (Poisson) stream, too dense to hear as rhythm.

## 13. Modulation parameters

Density drifts by up to 12 percent and the wash by up to 0.5 dB, separately, over 40 to 90 s [I].

## 14. Filter requirements

High-pass and low-pass on each layer.

## 15. Required effects

Output limiter only.

## 16. Stereo characteristics

Drops placed at random positions. Wide.

## 17. Composition rules

About 220 drops per second. Drop level varies within 9 dB, so none stands out.

## 18. Randomization boundaries

Drop time, pitch, level, position.

## 19. Evolution over a 90-minute session

Density moves between 180 and 260 per second over 10 to 20 minute spans.

## 20. Features explicitly avoided

Thunder, gusts, gutters, single loud drops. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- drop cloud
- drift
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 20% |
| Spectral centroid | 1100 to 2800 Hz |
| Left/right correlation | 0.0 to 0.5 |
| Onsets per minute | 0 to 6 |
| Loudness spread | at most 2 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
