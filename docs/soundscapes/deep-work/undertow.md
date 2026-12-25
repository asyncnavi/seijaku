# Undertow

Preset ID: `undertow`. Category: Deep Work.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Undertow

## 2. Target activity

Writing algorithms next to people who are talking.

## 3. Intended listener experience

Deep moving water heard from inside a hull. No notes at all.

## 4. Acoustic design rationale

The plainest deep work option. It exists for masking, and for people who find any tone distracting.

## 5. Scientific evidence and limitations

[E] Lowering speech intelligibility protects verbal short-term memory [haapakangas-2020]. [E] Steady sound disrupts recall least [bell-2019]. Limits: the benefit needs audible speech to hide. An office installation showed no significant gain over 26 weeks [lenne-2020].

## 6. Sound layers

- Body: broad noise bed
- Current: a second band that drifts in level

## 7. Oscillator types

None.

## 8. Noise characteristics

Body at -3 dB per octave (pink). Current at -6 dB per octave, limited to its band [T].

## 9. Frequency ranges

Body 90 Hz to 3.5 kHz. Current 180 to 700 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

None.

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Current drifts by up to 3 dB over 20 to 45 s. Body drifts by up to 1 dB [I, from R4].

## 14. Filter requirements

High-pass and low-pass per layer.

## 15. Required effects

Output limiter only.

## 16. Stereo characteristics

Wide. The body is strongly decorrelated and the current is nearly mono.

## 17. Composition rules

No events. Only drift.

## 18. Randomization boundaries

Drift targets and times. Spectrum limits are fixed.

## 19. Evolution over a 90-minute session

The balance between body and current wanders over 10 to 15 minute spans. Nothing is added or removed.

## 20. Features explicitly avoided

Wave crashes, bubbles and any recognisable water event. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- drift
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 600 to 1000 Hz |
| Left/right correlation | 0.0 to 0.5 |
| Onsets per minute | 0 to 1 |
| Loudness spread | at most 3 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
