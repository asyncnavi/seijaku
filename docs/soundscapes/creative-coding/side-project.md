# Side Project

Preset ID: `side-project`. Category: Creative Coding.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Side Project

## 2. Target activity

Evening hacking with no deadline.

## 3. Intended listener experience

Soft keys, a lazy beat, a good mood.

## 4. Acoustic design rationale

Enjoyment is the goal here. A relaxed groove with medium syncopation and warm chords.

## 5. Scientific evidence and limitations

[E] Medium syncopation gave the most pleasure [witek-2014]. [E] Lo-fi instrumentals neither helped nor hurt performance, although people sometimes felt helped [souza-2023]. Limits: it is mood music. It is not a study aid.

## 6. Sound layers

- Keys: electric-piano-like chords
- Bass: soft root notes
- Drums: muffled kick and brushed noise
- Bed: faint noise

## 7. Oscillator types

Phase-modulated sine for keys and bass, which brightens with touch and mellows as it rings. Sine for the kick.

## 8. Noise characteristics

Bed -4 dB per octave. Brush is short filtered noise.

## 9. Frequency ranges

Bass 55 to 110 Hz. Keys 165 to 660 Hz. Brush 2 to 7 kHz.

## 10. Tempo

74 BPM, fixed [T].

## 11. Harmonic structure

Eight-chord loop in E flat major with sevenths and ninths. One in six chords is substituted [I, from cheung-2019].

## 12. Rhythmic complexity

Medium syncopation. Swing of 58 percent [T].

## 13. Modulation parameters

Slow stereo tremolo on the keys at 0.7 Hz, 2.5 dB deep.

## 14. Filter requirements

Low-pass 2.6 kHz on the keys. Band-pass on the brush.

## 15. Required effects

Chorus, reverb of 2.4 s, tremolo, output limiter.

## 16. Stereo characteristics

Keys moderately wide. Bass and kick in the centre.

## 17. Composition rules

Play chords on one of three syncopated two-bar patterns. Some phrases end with a quiet two-note answer. Drop single drum hits at random, never the first beat.

## 18. Randomization boundaries

Patterns, answers, substitutions, small timing shifts up to 12 ms, note velocity, hit probability.

## 19. Evolution over a 90-minute session

Layers enter by fades over the first 4 minutes. Drums thin out for 2 to 3 minutes about every 15 minutes, by fading.

## 20. Features explicitly avoided

Vocal chops, vinyl crackle, drum fills, tempo change. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- electric piano voice
- sine osc
- kick
- noise hit
- envelope
- drift
- chorus
- reverb
- tremolo
- step sequencer
- chord loop
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 80% |
| Spectral centroid | 100 to 700 Hz |
| Left/right correlation | 0.4 to 1 |
| Onsets per minute | 40 to 260 |
| Loudness spread | at most 6 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.

## Variations

The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).

1. Electric piano at 74 beats per minute.
2. Late: 66, darker, with other chords.
3. Up: 84, soft bars and no drums.
