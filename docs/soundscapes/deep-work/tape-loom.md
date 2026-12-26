# Tape Loom

Preset ID: `tape-loom`. Category: Deep Work.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Tape Loom

## 2. Target activity

Familiar work that is long and slightly dull: migrations, tests, wiring.

## 3. Intended listener experience

Warm and slightly worn. Chords that arrive before you notice.

## 4. Acoustic design rationale

Chosen music reduced mind-wandering on an easy, monotonous task. This is the most musical deep work option, meant for easier stretches.

## 5. Scientific evidence and limitations

[E] Self-chosen music reduced mind-wandering without reliably faster reactions [kiss-2021]. [E] Mode changes added no cost to recall and tempo changes did [schweppe-2020]. Limits: harm from music appears on difficult tasks [cheah-2022], so this one is not for hard problems.

## 6. Sound layers

- Pad: saw chords, heavily filtered
- Tape bed: soft dark noise

## 7. Oscillator types

Band-limited sawtooth, two per note, detuned by a few cents equally in both ears. The second is quieter, so the pair never cancels out.

## 8. Noise characteristics

-4 dB per octave.

## 9. Frequency ranges

Pad fundamentals 110 to 392 Hz. Bed 150 Hz to 6 kHz.

## 10. Tempo

Free of tempo. Chords change every 32 to 48 s.

## 11. Harmonic structure

Major-key cycle of four seventh chords with common tones, in F [T].

## 12. Rhythmic complexity

None. Chord changes are irregular.

## 13. Modulation parameters

Pad cutoff moves between 500 and 900 Hz over 30 to 70 s. Pitch wow of 3 cents over 6 to 10 s [T]. Each note also opens by up to 1.3 octaves as it arrives, and closes again [T].

## 14. Filter requirements

State-variable low-pass on the pad, because its cutoff moves. High-pass and low-pass on the bed.

## 15. Required effects

Light saturation on the pad, chorus, reverb of 5 s. Output limiter.

## 16. Stereo characteristics

Moderate width.

## 17. Composition rules

Follow the four-chord cycle. One time in five, replace a chord with its relative.

## 18. Randomization boundaries

Hold time, substitutions, cutoff targets.

## 19. Evolution over a 90-minute session

Cutoff opens by up to 200 Hz by the middle of the session and closes again.

## 20. Features explicitly avoided

Drums, vinyl crackle (isolated clicks), melody. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- svf
- saw osc
- envelope
- drift
- chorus
- saturation
- reverb
- chord walk
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 45% |
| Spectral centroid | 250 to 700 Hz |
| Left/right correlation | 0.2 to 0.95 |
| Onsets per minute | 0 to 3 |
| Loudness spread | at most 5 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.

## Variations

The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).

1. Worn, warm chords in F major.
2. Evening: darker, slower to open, with other chords in another key.
3. Open: clear organ-like tones with wide gaps.
