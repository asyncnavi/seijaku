# Long Horizon

Preset ID: `long-horizon`. Category: Deep Work.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Long Horizon

## 2. Target activity

Hard problem solving in a room that is already quiet.

## 3. Intended listener experience

A held chord at the edge of attention, like light changing over an afternoon.

## 4. Acoustic design rationale

Some people should not use noise. This option is almost all tone, with the slowest harmony in the set.

## 5. Scientific evidence and limitations

[E] White and pink noise slightly hurt attention scores in people without ADHD [nigg-2024], so an option with little noise is needed. [E] Legato music alone did not lower recall [schlittmeier-2008b]. Limits: changing tones hurt verbal insight problems [marsh-2021]. Very slow change is an attempt to stay near the steady case, and it is untested.

## 6. Sound layers

- Pad: four additive voices
- Air: very quiet noise that hides the digital silence between partials

## 7. Oscillator types

Sine partials, six per voice, falling 11 dB per octave.

## 8. Noise characteristics

-3 dB per octave, about 24 dB below the pad.

## 9. Frequency ranges

Fundamentals 147 to 440 Hz. Partials to 2.6 kHz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

Suspended and add-nine voicings in G, equal temperament. No thirds in the outer voices, so nothing asks to resolve [T].

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Each voice breathes by up to 1 dB over 30 to 80 s.

## 14. Filter requirements

Low-pass 2.5 kHz on the pad.

## 15. Required effects

Reverb, 9 s. Output limiter.

## 16. Stereo characteristics

Wide pad through reverb. Dry partials near the centre.

## 17. Composition rules

Move one voice at a time, every 60 to 120 s, by a step or a common tone. Notes stay at least a minor third apart, or a fourth when the lower one is below A3.

## 18. Randomization boundaries

Which voice moves and where, from the fixed scale.

## 19. Evolution over a 90-minute session

Register rises by at most a fourth between minutes 20 and 60, then settles back.

## 20. Features explicitly avoided

Bass movement, resolution, noise as a main layer. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- additive osc
- envelope
- drift
- reverb
- voice-leading walk
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 200 to 600 Hz |
| Left/right correlation | 0.2 to 0.95 |
| Onsets per minute | 0 to 2 |
| Loudness spread | at most 4 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
