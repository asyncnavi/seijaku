# Open Canvas

Preset ID: `open-canvas`. Category: Creative Coding.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Open Canvas

## 2. Target activity

Exploring a new technology or thinking about a design.

## 3. Intended listener experience

Wide, bright and unhurried. Bells at a distance.

## 4. Acoustic design rationale

Creative work without a pulse. Notes arrive at chance moments from a scale in which every combination sounds agreeable.

## 5. Scientific evidence and limitations

[E] Major mode lifts mood [husain-2002]. [E] Listeners tend to like medium complexity [chmiel-2017]. Limits: evidence that sound aids creativity is weak and contradictory [ritter-2017], [threadgold-2019].

## 6. Sound layers

- Bells: soft decaying tones
- Pad: slow bright chord
- Air: quiet noise

## 7. Oscillator types

Decaying sine partials for bells. Sine partials for the pad.

## 8. Noise characteristics

-3 dB per octave, very quiet.

## 9. Frequency ranges

Bells 294 to 1175 Hz. Pad 147 to 440 Hz.

## 10. Tempo

Free. About 14 bell notes a minute.

## 11. Harmonic structure

D lydian. The pad moves between three chords every 50 to 80 s.

## 12. Rhythmic complexity

Random (Poisson) timing with a minimum gap of 0.8 s.

## 13. Modulation parameters

Pad voices breathe by up to 3 dB over 25 to 60 s.

## 14. Filter requirements

Low-pass 3.5 kHz on bells and 2 kHz on the pad.

## 15. Required effects

Reverb 8 s, delay, output limiter.

## 16. Stereo characteristics

Bells placed across the field. Wide reverb.

## 17. Composition rules

Prefer steps and small leaps. After a leap, move back. One time in eight, repeat the last three notes.

## 18. Randomization boundaries

Timing, pitch, position, velocity, echoes of earlier phrases.

## 19. Evolution over a 90-minute session

Bell rate moves between 8 and 20 per minute over 10 to 15 minutes. Register wanders separately by up to two scale steps.

## 20. Features explicitly avoided

Harsh bell attacks (30 ms onset), low drones, silence longer than 12 s between bells. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- modal voice
- additive osc
- envelope
- drift
- delay
- reverb
- poisson scheduler
- melody walk
- chord walk
- arc

## 22. Evaluation criteria

Measured by `cargo run -p renderer -- --check`, from minute 6 onward:

| Measure | Target |
|---|---|
| Integrated loudness | -23 LUFS, within 1 LU |
| True peak | at most -1 dBTP |
| Energy below 200 Hz | at most 35% |
| Spectral centroid | 220 to 900 Hz |
| Left/right correlation | 0.0 to 0.9 |
| Onsets per minute | 4 to 30 |
| Loudness spread | at most 7 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
