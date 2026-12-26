# Long Grass

Preset ID: `long-grass`. Category: Reading.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Long Grass

## 2. Target activity

Reading source code for an hour or more.

## 3. Intended listener experience

Wind over an open field, far from anything.

## 4. Acoustic design rationale

A more natural bed for people who find flat noise harsh. Bands move together, which is what makes wind sound like wind.

## 5. Scientific evidence and limitations

[E] Natural textures need correlated bands to sound real [mcdermott-2011]. [E] Regular and random level swings raise annoyance [schaffer-2018], so movement is small. Limits: a moving filter is a spectral change, the kind that disrupts recall [ellermeier-2014]. This is the riskiest reading design, and the movement is slow and narrow for that reason.

## 6. Sound layers

- Field: steady noise
- Near wind: a band whose centre and level move together
- Stems: a quiet high band that follows the near wind
- Far wind: a low band on its own, slower time

## 7. Oscillator types

None.

## 8. Noise characteristics

Field at -4 dB per octave. Wind is pink through a moving band-pass.

## 9. Frequency ranges

Field 120 Hz to 5 kHz. Near wind centre 380 to 620 Hz, stems 2.3 to 3.4 kHz, far wind 190 to 300 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

None.

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Near wind and stems share one slow random curve: up to 3 dB and 5 dB over 12 to 35 s. Far wind moves by up to 2 dB over 25 to 60 s.

## 14. Filter requirements

State-variable band-pass for the wind. High-pass and low-pass for the field.

## 15. Required effects

Output limiter only.

## 16. Stereo characteristics

Wind drifts slowly within the middle half of the field.

## 17. Composition rules

Brighter means louder, always together.

## 18. Randomization boundaries

Curve targets and times.

## 19. Evolution over a 90-minute session

Movements become up to half as slow again over the first 30 minutes, then hold that pace.

## 20. Features explicitly avoided

Whistling resonance, gusts, birds, insects. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- svf
- drift
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 550 to 1100 Hz |
| Left/right correlation | 0.1 to 0.8 |
| Onsets per minute | 0 to 1 |
| Loudness spread | at most 3.5 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.

## Variations

The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).

1. Wind through grass, with a far wind behind it.
2. Tall pines: higher and thinner.
3. Low dunes: low and sheltered, with no leaves.
