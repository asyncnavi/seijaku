# Midnight Kernel

Preset ID: `midnight-kernel`. Category: Deep Work.

Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the [literature review](../../research/00-literature-review.md#design-rules).

## 1. Name

Midnight Kernel

## 2. Target activity

Long implementation sessions: business logic, services, refactors.

## 3. Intended listener experience

A dark room with a machine asleep in it. Present for a minute, then forgotten.

## 4. Acoustic design rationale

A continuous bed hides nearby speech and a slow drone gives the noise a sense of place. The original idea used brown noise. The research moved the bed to between pink and brown and reduced its lowest octaves.

## 5. Scientific evidence and limitations

[E] Continuous noise offset office noise in recall tests and legato music did not [schlittmeier-2008b]. [E] Noise dominated by energy below 200 Hz impaired reasoning-type tasks [liang-2024]. [I] Connected tones are the safer kind [schlittmeier-2008a]. Limits: no study used programmers, drones or sessions this long, and steady noise slightly hurt people without ADHD on attention tasks [nigg-2024].

## 6. Sound layers

- Bed: one continuous noise layer
- Drone: three-voice chord with long crossfades
- Root: one quiet fixed 73 Hz sine

## 7. Oscillator types

Triangle for the drone, sine for the root. Triangle has weak upper harmonics, so it stays soft.

## 8. Noise characteristics

Slope -4.5 dB per octave in power density [T], within the range where darker noise was preferred [hongisto-2015].

## 9. Frequency ranges

Bed 110 Hz to 5 kHz. Drone 147 to 330 Hz fundamentals. Quiet root at 73 Hz.

## 10. Tempo

Free of tempo. There is no pulse.

## 11. Harmonic structure

D minor pentatonic voicings built on open fifths. Four chords that share at least one note [T].

## 12. Rhythmic complexity

None.

## 13. Modulation parameters

Bed level drifts by up to 1.5 dB over 25 to 60 s. Each drone voice swells by up to 2 dB over 40 to 90 s [I, from R4].

## 14. Filter requirements

High-pass 110 Hz and low-pass 5 kHz on the bed. Low-pass 700 Hz on the drone.

## 15. Required effects

Reverb on the drone, 6 s. Output limiter.

## 16. Stereo characteristics

Bed partly decorrelated. Drone voices panned slightly apart. No detuning between the ears.

## 17. Composition rules

Hold each chord for 3 to 5 minutes, then crossfade voice by voice over 20 s. Never repeat a chord immediately.

## 18. Randomization boundaries

Chord order, hold time, drift targets. Pitch set, voicings and timbre are fixed.

## 19. Evolution over a 90-minute session

0-5 min: bed first, drone fades in slowly. 5-75 min: chords turn over and the part of the bed above 600 Hz moves by up to 2 dB. 75-90 min and after: the same process, with no ending.

## 20. Features explicitly avoided

Brown noise as a focus claim, melody, chord changes that move every voice at once. No words or voice-like filters (R1), no abrupt stop or new layer (R3), no binaural beats or 8 to 40 Hz modulation (R7).

## 21. Required Rust DSP primitives

- tilt noise
- biquad
- triangle osc
- sine osc
- envelope
- drift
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
| Spectral centroid | 350 to 800 Hz |
| Left/right correlation | 0.2 to 0.8 |
| Onsets per minute | 0 to 1 |
| Loudness spread | at most 3 LU |

Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. Compare with silence where possible.
