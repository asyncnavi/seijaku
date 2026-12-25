# Paper Lantern

Preset ID: `paper-lantern`. Category: Reading.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Paper Lantern

## 2. Target activity

Learning unfamiliar concepts in a quiet room, for people who dislike noise.

## 3. Intended listener experience

One warm chord that glows and dims.

## 4. Acoustic design rationale

Tone without melody. A single unchanging chord removes the harmonic movement that could compete with reading.

## 5. Scientific evidence and limitations

[E] Non-lyrical music was close to zero effect on reading [vasilev-2018]. [E] Chords in very low and very high registers were rated less consonant [eerola-2022], so it sits in the middle. Limits: usual study music lengthened reading time in one study [que-2023]. A held chord may avoid that, and nobody has tested it.

## 6. Sound layers

- Glow: four sine-rich voices

## 7. Oscillator types

Sine partials, three per voice.

## 8. Noise characteristics

None.

## 9. Frequency ranges

Fundamentals 196 to 494 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

One major add-nine chord on G [T].

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

The whole chord swells by up to 2 dB over 35 to 80 s, all voices together.

## 14. Filter requirements

Low-pass 1.5 kHz.

## 15. Required effects

Reverb, 7 s. Output limiter.

## 16. Stereo characteristics

Narrow to moderate.

## 17. Composition rules

Pitch is constant.

## 18. Randomization boundaries

Swell targets only.

## 19. Evolution over a 90-minute session

The upper partials fade by 3 dB across the first hour, so the sound gets softer in tone.

## 20. Features explicitly avoided

Noise, chord changes, bass. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- biquad
- additive osc
- envelope
- drift
- reverb
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 220 to 480 Hz |
| Left/right correlation | 0.3 to 1 |
| Onsets per minute | 0 to 1 |
| Loudness spread | at most 4 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
