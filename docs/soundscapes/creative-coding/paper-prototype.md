# Paper Prototype

Preset ID: `paper-prototype`. Category: Creative Coding.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Paper Prototype

## 2. Target activity

Interface design, sketching and layout work.

## 3. Intended listener experience

Wooden bars and small patterns that keep rearranging themselves.

## 4. Acoustic design rationale

Playful and light, with no drums. Two short motifs of different length drift against each other, so the detail changes while the parts stay the same.

## 5. Scientific evidence and limitations

[E] Familiarity raised liking in incidental listening [szpunar-2004]. [E] Surprise pleases in a predictable context [cheung-2019]. Limits: changing tones hurt verbal insight problems [marsh-2021], so switch away when stuck on a hard one.

## 6. Sound layers

- Wood: five-step motif
- Soft metal: eight-step motif, an octave lower
- Pad: soft sine chord

## 7. Oscillator types

Decaying sine partials. Wood is short with marimba-like ratios (1, 3.95, 9.4). Soft metal rings for longer, with ratios near a vibraphone (1, 4, 10.1).

## 8. Noise characteristics

None.

## 9. Frequency ranges

Mallets 131 to 1050 Hz. Pad 110 to 392 Hz.

## 10. Tempo

92 BPM, fixed [T].

## 11. Harmonic structure

C major pentatonic, with the pad moving between four chords every 8 bars.

## 12. Rhythmic complexity

Polymetric, five against eight. Medium complexity.

## 13. Modulation parameters

Mallet level drifts by up to 2 dB over 20 to 50 s.

## 14. Filter requirements

Low-pass 4 kHz on the mallets.

## 15. Required effects

Quarter-note delay, light chorus on the pad, reverb 3 s, output limiter.

## 16. Stereo characteristics

Wood left of centre, soft metal right.

## 17. Composition rules

Replace one note of a motif every 8 to 16 bars. A note may only move by one or two scale steps.

## 18. Randomization boundaries

Which note changes, rests (15 percent), velocity.

## 19. Evolution over a 90-minute session

Motif density moves between 50 and 85 percent over 10 minute spans. The original motif returns about every 20 minutes.

## 20. Features explicitly avoided

Drums, dissonant clashes, bright metallic attacks. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- biquad
- modal voice
- additive osc
- envelope
- drift
- chorus
- delay
- reverb
- step sequencer
- motif mutation
- chord loop
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 220 to 900 Hz |
| Left/right correlation | 0.2 to 0.95 |
| Onsets per minute | 80 to 320 |
| Loudness spread | at most 6 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.

## Variations

The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).

1. Wood and soft metal in C major at 92 beats per minute.
2. Folded: 74, A minor, muted thumb-piano tones.
3. Glass: 106, G major, glass above soft metal.
