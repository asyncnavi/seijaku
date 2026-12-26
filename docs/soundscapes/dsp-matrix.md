# DSP dependency matrix

Generated from `tools/soundscapes/specs.py`. The output limiter is used by all 16.

| Primitive | Uses | midnight-kernel | undertow | long-horizon | tape-loom | steady-state | idle-loop | cold-aisle | watchpoint | quiet-stacks | rain-on-slate | paper-lantern | long-grass | side-project | hot-reload | paper-prototype | open-canvas |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biquad | 16 | x | x | x | x | x | x | x | x | x | x | x | x | x | x | x | x |
| drift | 15 | x | x | x | x |  | x | x | x | x | x | x | x | x | x | x | x |
| arc | 13 | x | x | x | x |  | x | x |  |  | x | x | x | x | x | x | x |
| tilt noise | 13 | x | x | x | x | x | x | x | x | x | x |  | x | x |  |  | x |
| reverb | 11 | x |  | x | x |  | x |  | x |  | x | x |  | x | x | x | x |
| envelope | 10 | x |  | x | x |  | x |  | x |  |  | x |  | x | x | x | x |
| chorus | 6 | x |  |  | x |  | x |  |  |  |  |  |  | x | x | x |  |
| additive osc | 5 |  |  | x |  |  |  |  | x |  |  | x |  |  |  | x | x |
| sine osc | 4 | x |  |  |  |  | x | x |  |  |  |  |  | x |  |  |  |
| svf | 4 | x |  |  | x |  |  |  |  |  |  |  | x |  | x |  |  |
| chord loop | 3 |  |  |  |  |  |  |  |  |  |  |  |  | x | x | x |  |
| chord walk | 3 | x |  |  | x |  |  |  |  |  |  |  |  |  |  |  | x |
| delay | 3 |  |  |  |  |  |  |  |  |  |  |  |  |  | x | x | x |
| saturation | 3 | x |  |  | x |  |  |  |  |  |  |  |  |  | x |  |  |
| saw osc | 3 | x |  |  | x |  |  |  |  |  |  |  |  |  | x |  |  |
| step sequencer | 3 |  |  |  |  |  |  |  |  |  |  |  |  | x | x | x |  |
| kick | 2 |  |  |  |  |  |  |  |  |  |  |  |  | x | x |  |  |
| modal voice | 2 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | x | x |
| noise hit | 2 |  |  |  |  |  |  |  |  |  |  |  |  | x | x |  |  |
| arpeggiator | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  | x |  |  |
| beat clock | 1 |  |  |  |  |  | x |  |  |  |  |  |  |  |  |  |  |
| drop cloud | 1 |  |  |  |  |  |  |  |  |  | x |  |  |  |  |  |  |
| electric piano voice | 1 |  |  |  |  |  |  |  |  |  |  |  |  | x |  |  |  |
| melody walk | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  | x |
| motif mutation | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | x |  |
| poisson scheduler | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  | x |
| square osc | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  | x |  |  |
| tremolo | 1 |  |  |  |  |  |  |  |  |  |  |  |  | x |  |  |  |
| triangle osc | 1 | x |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| voice-leading walk | 1 |  |  | x |  |  |  |  |  |  |  |  |  |  |  |  |  |
