# Scope decisions against the original brief

| Brief | What we build | Reason |
|---|---|---|
| Sine, triangle, square, sawtooth, low-frequency oscillators | All | Each is used by at least one specification |
| White, pink, brown and environmental noise | All, from one tilt filter plus the drop cloud | One implementation is easier to test |
| Low-pass, high-pass, band-pass, biquad | All, plus a state-variable filter | The latter is for moving cutoffs |
| Attack, decay, sustain, release | All | Pads use attack, sustain and release. Decay is tested but no soundscape needs it |
| Delay, reverb, pan, tremolo, limiter | All | Each is used |
| Dynamic range control | Limiter only | See "Left out on purpose" in the engine document |
| Session evolution | An `Arc` block | Every category needs slow change over 90 minutes |
| `renderer` crate | Added | The brief asks for the command but the tree omits it |
| `packages/presets` | Names and descriptions only | Sound parameters live in Rust, so there is one source of truth |
