# Hot Reload

Preset ID: `hot-reload`. Category: Creative Coding.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Hot Reload

## 2. Target activity

Hackathons and fast prototyping.

## 3. Intended listener experience

Forward motion. The build is green.

## 4. Acoustic design rationale

The most energetic option. A clear pulse with simple harmony and an arpeggio that evolves slowly.

## 5. Scientific evidence and limitations

[E] Faster tempo raises arousal [husain-2002]. [E] Moderately fast music with a clear pulse improved mood and sped responses [orpella-2025], in a company-funded study with no silence condition. Limits: fast and loud together hurt reading [thompson-2012].

## 6. Sound layers

- Arpeggio: plucked saw
- Bass: hollow square
- Kick: soft four to the bar
- Hat: light noise
- Pad: quiet saw chord

## 7. Oscillator types

Two band-limited saws, 11 cents apart, for the arpeggio. Square for the bass and saws for the pad. Sine for the kick.

## 8. Noise characteristics

Hat is short high-passed noise.

## 9. Frequency ranges

Bass 49 to 98 Hz. Arpeggio 196 to 784 Hz. Hat 5 to 10 kHz.

## 10. Tempo

112 BPM, fixed [T].

## 11. Harmonic structure

Four-chord loop in G mixolydian, 4 bars each. The mode may change to major between cycles.

## 12. Rhythmic complexity

Low to medium syncopation: straight pulse, arpeggio in groups of three over four.

## 13. Modulation parameters

Arpeggio cutoff moves between 700 Hz and 2.4 kHz over 30 to 60 s.

## 14. Filter requirements

State-variable low-pass on the arpeggio. Low-pass on bass and pad.

## 15. Required effects

Dotted-eighth delay, light saturation and chorus on the pad, reverb 2.4 s, output limiter.

## 16. Stereo characteristics

Arpeggio echoes alternate sides. Bass and kick in the centre.

## 17. Composition rules

Choose arpeggio notes from the current chord. Change one step of the pattern every 4 bars. The bass plays a busier bar at the end of every fourth.

## 18. Randomization boundaries

Pattern mutations, velocity, extra quiet hats, the colour of each hat, cutoff targets.

## 19. Evolution over a 90-minute session

Energy rises and falls in waves of about 12 minutes through cutoff and arpeggio density. The kick fades and never drops out suddenly.

## 20. Features explicitly avoided

Build-ups with a drop, risers, crashes, vocal samples. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- biquad
- svf
- saw osc
- square osc
- kick
- noise hit
- envelope
- drift
- chorus
- saturation
- delay
- reverb
- step sequencer
- arpeggiator
- chord loop
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 80% |
| Spectral centroid | 120 to 1400 Hz |
| Left/right correlation | 0.4 to 1 |
| Onsets per minute | 150 to 480 |
| Loudness spread | at most 6 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.

## Variations

The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).

1. Bright saws in G mixolydian at 112 beats per minute.
2. Night: 98, hollow tones in D dorian, half-time kick.
3. Dawn: 124, glassy plucks in D major.
