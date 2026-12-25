# Steady State

Preset ID: `steady-state`. Category: Debugging.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Steady State

## 2. Target activity

Reading logs and tracing execution near other people.

## 3. Intended listener experience

Nothing happens. That is the point.

## 4. Acoustic design rationale

The strictest soundscape. It borrows the spectrum shape used in office speech masking and never changes.

## 5. Scientific evidence and limitations

[E] Loud speech noise reduced fault fixing [romano-2018]. [E] A reference office masking spectrum fell 5 dB per octave from 125 Hz to 8 kHz [hongisto-2017]. [I] That figure is probably measured in bands, which equals -8 in power density. Starting at 125 Hz would put about two thirds of the energy below 200 Hz and break rule R5, so ours starts at 190 Hz and is not the tested spectrum. Limits: masking in a real office did not improve measured outcomes [lenne-2020].

## 6. Sound layers

- Mask: one static noise layer

## 7. Oscillator types

None.

## 8. Noise characteristics

-8 dB per octave in power density.

## 9. Frequency ranges

190 Hz to 8 kHz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

None.

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

None. The noise is stationary by design.

## 14. Filter requirements

Second-order high-pass 190 Hz and low-pass 8 kHz.

## 15. Required effects

Output limiter only.

## 16. Stereo characteristics

Moderately decorrelated, so it sits outside the head.

## 17. Composition rules

None.

## 18. Randomization boundaries

Only the noise samples.

## 19. Evolution over a 90-minute session

None after the opening fade. Minute 90 has the same statistics as minute 5.

## 20. Features explicitly avoided

Any drift, tone or event. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 50% |
| Spectral centroid | 280 to 450 Hz |
| Left/right correlation | 0.3 to 0.8 |
| Onsets per minute | 0 to 0.5 |
| Loudness spread | at most 1 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
