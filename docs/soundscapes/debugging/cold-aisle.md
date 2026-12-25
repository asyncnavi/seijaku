# Cold Aisle

Preset ID: `cold-aisle`. Category: Debugging.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Cold Aisle

## 2. Target activity

Production incidents and infrastructure work.

## 3. Intended listener experience

Standing between server racks: cool air, a faint steady hum.

## 4. Acoustic design rationale

A familiar place for the audience. Air noise with a narrow presence band masks speech, and the hum gives it identity.

## 5. Scientific evidence and limitations

[E] Tones at 50 and 110 Hz added no annoyance to quiet noise, while higher ones did [hongisto-2018], so the hum stays low. [E] Steady sound disrupts recall least [bell-2019]. Limits: the tone study used unwanted sounds at low level. Choosing a hum on purpose is taste.

## 6. Sound layers

- Air: broad noise
- Vent: a gentle resonance in the air
- Hum: three fixed low tones

## 7. Oscillator types

Sine.

## 8. Noise characteristics

Air at -3.5 dB per octave. Vent is a second pink layer through a wide band-pass.

## 9. Frequency ranges

Air 120 Hz to 7 kHz. Vent centred on 850 Hz. Hum 55, 110 and 165 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

One harmonic series, never changing.

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Air and vent drift by up to 0.8 dB over 40 to 90 s. The hum is constant.

## 14. Filter requirements

High-pass, low-pass and band-pass.

## 15. Required effects

Output limiter only.

## 16. Stereo characteristics

Widest of the debugging set. Hum in the centre.

## 17. Composition rules

None.

## 18. Randomization boundaries

Drift targets only.

## 19. Evolution over a 90-minute session

The vent band rises and falls by 1.5 dB over 15 minute spans.

## 20. Features explicitly avoided

Alarms, beeps, fan speed changes, drive clicks. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- sine osc
- drift
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 40% |
| Spectral centroid | 900 to 1700 Hz |
| Left/right correlation | 0.0 to 0.5 |
| Onsets per minute | 0 to 0.5 |
| Loudness spread | at most 1.5 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
