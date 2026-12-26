# Idle Loop

Preset ID: `idle-loop`. Category: Debugging.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Idle Loop

## 2. Target activity

Working step by step through a reproduction or a bisect.

## 3. Intended listener experience

A slow, soft, regular tick of a machine that is fine.

## 4. Acoustic design rationale

A pulse can feel supportive, and an unchanging one is the least risky kind. The pitch and timing never vary.

## 5. Scientific evidence and limitations

[E] A repeated tone did not disrupt problem solving, while changing tones did [marsh-2021]. [E] Regular rhythm did not sharpen attention in preregistered tests [romancaballero-2024], so the pulse is there for feel only. Limits: an unexpected change in a repeated sequence captures attention [bell-2019], so the pulse must never skip or stop suddenly.

## 6. Sound layers

- Pulse: one soft repeated note
- Pad: a very quiet open fifth
- Bed: low noise

## 7. Oscillator types

Six decaying sines for the pulse, two of them 0.4 Hz apart so that the tone turns slowly as it rings. Soft sines for the pad.

## 8. Noise characteristics

-4 dB per octave.

## 9. Frequency ranges

Pulse 220 to 294 Hz. Bed 140 Hz to 4 kHz.

## 10. Tempo

50 BPM, fixed for the whole session [T].

## 11. Harmonic structure

One note over a held fifth.

## 12. Rhythmic complexity

Isochronous. The simplest possible.

## 13. Modulation parameters

Bed drifts by up to 0.8 dB over 30 to 60 s, and each pad note by up to 2 dB.

## 14. Filter requirements

High-pass and low-pass on the bed.

## 15. Required effects

Light chorus on the pad. Reverb, 3.5 s. Output limiter.

## 16. Stereo characteristics

Pulse in the centre. Bed moderately wide.

## 17. Composition rules

Play the same note on every beat. Attack 90 ms, so there is no click.

## 18. Randomization boundaries

Noise and pad levels. The pulse has no randomness.

## 19. Evolution over a 90-minute session

Pulse level fades between two close settings, 3 dB apart, over 10 minute spans.

## 20. Features explicitly avoided

Accents, fills, skipped beats, sharp attacks. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- sine osc
- envelope
- drift
- chorus
- reverb
- beat clock
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 350 to 900 Hz |
| Left/right correlation | 0.3 to 0.9 |
| Onsets per minute | 45 to 55 |
| Loudness spread | at most 2 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.

## Variations

The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).

1. A soft low pulse at 50 beats per minute.
2. A dry wooden bar at 47.
3. A high glass bowl at 54.
