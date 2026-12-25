# Quiet Stacks

Preset ID: `quiet-stacks`. Category: Reading.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Quiet Stacks

## 2. Target activity

Papers and system design books.

## 3. Intended listener experience

The room tone of a library basement.

## 4. Acoustic design rationale

The smallest sound that still fills silence. Meant for low volume.

## 5. Scientific evidence and limitations

[E] Noise was close to neutral for reading on average, and silence was not beaten [vasilev-2018]. [E] Louder background sequences lowered recall [alikadic-2022], so the interface suggests a low level here. Limits: it does not mask speech well. In a quiet room, silence is the better first try.

## 6. Sound layers

- Room: one dark noise layer

## 7. Oscillator types

None.

## 8. Noise characteristics

-6 dB per octave above 200 Hz. This is brown in slope, chosen for softness and not for any cognitive claim [T].

## 9. Frequency ranges

200 to 900 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

None.

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Drifts by up to 0.7 dB over 60 to 120 s.

## 14. Filter requirements

Second-order high-pass 200 Hz and low-pass 900 Hz.

## 15. Required effects

Output limiter only.

## 16. Stereo characteristics

Narrow, close to mono.

## 17. Composition rules

None.

## 18. Randomization boundaries

Drift targets only.

## 19. Evolution over a 90-minute session

None that is meant to be noticed.

## 20. Features explicitly avoided

Hiss, page turns, footsteps, coughs. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- drift

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 40% |
| Spectral centroid | 280 to 430 Hz |
| Left/right correlation | 0.8 to 0.99 |
| Onsets per minute | 0 to 0.5 |
| Loudness spread | at most 1.5 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
