# Watchpoint

Preset ID: `watchpoint`. Category: Debugging.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Watchpoint

## 2. Target activity

Understanding an unfamiliar codebase.

## 3. Intended listener experience

Calm and awake. A still chord with slowly shifting light on it.

## 4. Acoustic design rationale

A test of one finding: level movement is less disruptive than pitch or timbre movement. The chord never changes; only the balance does.

## 5. Scientific evidence and limitations

[E] Level change alone generally did not disrupt recall, and pitch or spectral change did [ellermeier-2014]. Limits: raising one note against another does alter the spectrum, so this is only close to a pure level change. That source is a review of short recall tasks.

## 6. Sound layers

- Pad: five fixed notes, each breathing on its own
- Bed: quiet noise

## 7. Oscillator types

Sine partials, four per voice.

## 8. Noise characteristics

-4 dB per octave.

## 9. Frequency ranges

Fundamentals 131 to 392 Hz. Bed 120 Hz to 3 kHz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

One open chord: C, G, D, G, held for the whole session, with an added A [T].

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Each note drifts by up to 4 dB over 25 to 70 s, independently.

## 14. Filter requirements

Low-pass 1.8 kHz on the pad. High-pass and low-pass on the bed.

## 15. Required effects

Reverb, 5 s. Output limiter.

## 16. Stereo characteristics

Notes spread evenly from left to right.

## 17. Composition rules

Pitch is constant. Only levels move.

## 18. Randomization boundaries

Drift targets and times for each note.

## 19. Evolution over a 90-minute session

The quietest note changes over tens of minutes. The chord does not.

## 20. Features explicitly avoided

Any pitch change, filter sweep or event. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- additive osc
- envelope
- drift
- reverb

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 45% |
| Spectral centroid | 250 to 550 Hz |
| Left/right correlation | 0.0 to 0.9 |
| Onsets per minute | 0 to 1 |
| Loudness spread | at most 4 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
