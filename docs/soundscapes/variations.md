# Variations

Eight soundscapes have three variations each. A button in the player shows which
one plays, for example "Variation 2/3", and moves to the next one. The other
eight have one version, so the button is hidden there.

No study that we found tested a button like this. The design is our inference
from the sources below.

## What the research suggests

| Finding | What we do |
|---|---|
| Self-chosen music reduced mind-wandering in one study of 40 people, without reliably faster reactions [kiss-2021] | The listener picks. Nothing picks for them |
| Hearing music that does not match what a person needs is linked to lower mood [keeler-2025] | One press changes it, and plays it even while paused |
| Familiar music was liked more in incidental listening [szpunar-2004] | A small fixed set in a fixed order, so that a favourite can be found again. The choice is remembered for each soundscape |
| People got used to a background sound only when the same material returned, in one study [bell-2012]. Others found no such change [bell-2019] | One variation keeps one palette for the whole session (R8) |
| Unexpected changes capture attention [bell-2019] | Variations never change by themselves |

None of this shows that changing the variation helps with work (R11).

## Why the first button failed

It only gave the engine a new random seed. That changes the order of events, and
not the sound. We measured the distance between two seeds of 11 soundscapes with
the same measure that keeps soundscapes apart in `renderer --check`:

| Change | Distance |
|---|---|
| A new seed (the old button) | 0.1 to 2.8, with a median of 1.0 |
| Another variation | 3.0 or more, over six seeds |

Later, the seed also picked one of three versions, so another press would have given
the same one a third of the time. Two of those pairs measured 0.7 and 1.2.

## Rules for a variation

- It differs in more than key: also in instrument, chords, rhythm or density.
- It meets every target of its soundscape. The targets were not changed.
- Its distance from the others is at least 3.0, the limit between soundscapes.
  `renderer --check` fails otherwise.
- It continues the session at its age. Entrances take up to 90 seconds, and playing
  them again would hide the difference.

The distance adds up differences in spectrum, note rate, width, level movement and
tonality. It barely sees chords or tempo, and it cannot say whether people hear a
change. That needs listeners.
