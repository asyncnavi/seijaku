# Literature review

**Question.** What does the evidence say about sound that programmers could
choose to keep on for 60 to 120 minutes?

**Short answer.** No study shows that background sound makes programmers
produce better work. Averaged over tasks, instrumental background sound is close
to neutral and silence is hard to beat. The supported reasons to use sound are
that it can hide intelligible speech, that chosen music can improve mood, and
that it can reduce mind-wandering on easy tasks. Seijaku should therefore aim
to be pleasant and to do no harm. It should not promise focus.

## How this review was done

- 115 sources across 19 topics, collected on 25 December 2026 through web
  search, Crossref and Europe PMC.
- Every source was opened. 51 were read in full and 64 only as abstracts, and the
  [matrix](05-evidence-matrix.md) marks which.
- Each topic included a search for null, contradictory and failed-replication
  results.
- `tools/research/build.py --check` compares each DOI's title, year and first
  author with the registry, and looks for corrections and retractions.
- This is a structured narrative review by AI agents with a scripted citation
  check. It is not a preregistered systematic review. No second person screened
  the sources, and the confidence levels are judgements.

Two problems found on the way are worth knowing. [faerovik-2025], a study of how
noise colours feel, was retracted at its authors' request, so it supports
nothing here. The abstract of [souza-2023] says that lyrics hurt reading, but its
Table 1 shows a credible difference only from instrumental music, not from
silence. We follow the table.

## What the evidence says

### Music compared with silence

Confidence: high for "no average benefit".

A meta-analysis found no overall effect of background music, with harm to reading
and memory and gains in emotion and sport [kampfe-2011]. A review of 154
experiments found mostly null results, harm on difficult tasks and one positive
effect [cheah-2022]. Lo-fi hip-hop neither credibly helped nor hurt four tasks,
although listeners sometimes felt helped [souza-2023]. Self-chosen music reduced
mind-wandering on an easy vigilance task without faster reactions [kiss-2021]. A
later study from the same group did find slightly faster reactions [kiss-2024].

**Consequence.** Feeling focused and performing better are different outcomes. We
can design for the first and must not claim the second.

### Words and voices

Confidence: high.

In a meta-analysis of 65 studies, music with lyrics (g = -0.35) and intelligible
speech (g = -0.34) hurt reading most, and music without lyrics was close to zero
[vasilev-2018]. Performance falls as background speech becomes easier to
understand [haapakangas-2020].

### Change, and broken expectations

Confidence: high for serial recall, low for programming.

Ignored sound that keeps changing disrupts the recall of ordered lists more than
steady sound does, as confirmed in 273 people [bell-2019]. Pitch or spectral
change is what matters; level change alone generally does not cause it
[ellermeier-2014]. Detached notes were worse than connected ones
[schlittmeier-2008a]. Tempo changes added a cost and mode changes did not
[schweppe-2020]. An unexpected freeze on one note was worse than expected melodic
change [roer-2014a], so a sudden stop is an event too.

These tasks last seconds and involve lists. Whether they predict code reading is
unknown.

### Habituation

Confidence: low. Studies conflict.

Some found that disruption disappeared after about 20 minutes [banbury-1997],
[bell-2012] or eased after a few repetitions [roer-2014b]. Others found none
across sessions [hellbruck-1996], [bell-2019]. We cannot rely on people getting
used to a distracting sound.

### Masking

Confidence: moderate.

Hiding speech is the best-supported function of a noise layer. Continuous noise
reduced the harm of office noise and legato music did not
[schlittmeier-2008b]. The benefit depends on there being speech to hide. A
26-week office installation found no significant improvement [lenne-2020], and
workload was lowest in quiet [jahncke-2016]. Water sounds won in a laboratory
[haapakangas-2011] and lost to steady noise in an office [hongisto-2017].

### Coloured noise

Confidence: moderate for white and pink, very low for brown.

White and pink noise slightly helped young people with ADHD or strong symptoms
(g = 0.249) and slightly hurt those without (g = -0.212). The same meta-analysis
found no brown noise studies [nigg-2024]. One direct attention test of brown noise
was null [defrancesco-2025], and one study of 22 people was positive [lu-2020].

Dark noise cuts both ways. A steep slope was the most satisfying in one study
[hongisto-2015], while strong low-frequency energy was more annoying in another
[schaffer-2018]. Noise dominated by energy below 200 Hz impaired reasoning-type
tasks in a small meta-analysis [liang-2024].

**Slope convention.** Papers mix two conventions that differ by 3 dB per octave.
In power density, white is 0, pink is -3 and brown is -6 dB per octave. Measured
in octave bands, the same three are +3, 0 and -3. This project always states
**power density**.

### Amplitude modulation and "neural entrainment"

Confidence: very low for any benefit.

The main positive study found that 16 Hz modulation helped only as an interaction
with ADHD symptoms and time (p = 0.048) [woods-2024]. A 2026 correction to that
paper disclosed that its lead author is an employee of Brain.fm, which made the
music. We found no independent replication. Separately, modulation of noise at
1 to 16 Hz was as annoying as a level increase of 4 to 12 dB [virjonen-2019].
Preregistered tests did not support the idea that regular rhythm sharpens
attention at the beat [romancaballero-2024].

### Binaural beats

Confidence: moderate for "no dependable benefit".

An early meta-analysis was positive [garciaargibay-2019]. Later work was not. A
home study of 1,000 people found lower scores with beats [klichowski-2023], and a
follow-up of 1,709 found no meaningful benefit [klichowski-2026]. Most reviewed
EEG studies contradicted entrainment [ingendoh-2023]. A few small positive results
at 40 Hz have not been replicated.

### Arousal and tempo

Confidence: moderate that arousal matters, low on any target.

Tempo changes arousal [husain-2002] and the speed of overt behaviour, but had no
overall effect on performance [kampfe-2011]. Reading suffered only when music was
both fast (150 bpm) and loud (72.4 dB) [thompson-2012]. The Yerkes-Dodson "law"
has weak foundations [corbett-2015]. No source gives an optimal BPM.

### Creativity

Confidence: low.

Evidence points both ways. Happy music raised idea generation in one planned
comparison that did not survive wider correction [ritter-2017]. Instrumental music
lowered verbal insight scores [threadgold-2019]. The claim that 70 dB of ambient
noise helps creativity rests on one paper [mehta-2012], and we could not verify an
adult replication.

### Liking, novelty and repetition

Confidence: moderate, but for pleasure and not for work.

Attentive listeners tend to like medium complexity [chmiel-2017]. Medium
syncopation gave the most pleasure and urge to move [witek-2014]. With incidental
listening, familiarity raised liking [szpunar-2004], [madison-2017]. A stable
identity with small variations is a reasonable reading.

### Generative music

Confidence: low.

A Markov system matched the best neural system on short excerpts, and both trailed
human composers [yin-2023]. We found no controlled comparison of generated and
looped audio for fatigue. **That generative variation reduces fatigue is this
project's hypothesis, not a finding.**

### Long listening and safety

Confidence: moderate for annoyance, high for hearing limits.

Loudness dominates annoyance; sharpness, roughness and fluctuation add to it
[fastl-2005]. The WHO-ITU allowance for adults is equivalent to 80 dBA for 40
hours a week [who-itu-2019]. A browser cannot know the level at the ear.

### Programmers

Confidence: low.

Field studies found better self-rated mood and quality with chosen music, without
control groups [lesiuk-2005], [lesiuk-2010]. A test of modeling quality found no
change [lesiuk-2011]. Students fixed fewer faults under loud speech noise
[romano-2018]. A 15-person replication found this over 30 minutes and not
significantly over 60 [romano-2020].

## People for whom silence is better

Silence is a valid choice and often the best one. It is the safer choice for
someone who dislikes the sound [johansson-2012], is working on something hard
[cheah-2022] or already has a quiet room [jahncke-2016]. Evidence on personality
conflicts [kussner-2017], [cheah-2022], so we do not assign sounds by personality.
Liking a sound does not show that it helps [bell-2023].

## Design rules

The soundscape specifications cite these by number.

| Rule | Basis |
|---|---|
| **R1** No words, voices or vowel-like filtering | Evidence for words [vasilev-2018]. Inference for voice-like timbre |
| **R2** Tones connect and swell. No sharp attacks outside Creative Coding | Evidence from serial recall [schlittmeier-2008a] |
| **R3** No abrupt tempo change, stop, or new layer. Layers fade | Evidence [schweppe-2020], [roer-2014a]. Fade lengths are taste |
| **R4** Noise level drifts slowly and shallowly, well below 1 Hz | Evidence [virjonen-2019], [schaffer-2018] |
| **R5** Energy below 200 Hz stays under half of the total, unweighted. Creative Coding is exempt, because bass and kick are part of the music | Evidence that dominance is a problem [liang-2024]. Our limit is taste |
| **R6** Noise is pink or darker, never white | Weak evidence on comfort [lu-2020] |
| **R7** No binaural beats, and no 8 to 40 Hz modulation | Evidence of no dependable benefit [klichowski-2026], [virjonen-2019] |
| **R8** One fixed palette per session, varied inside set limits. Only the listener changes it | Inference from [bell-2012], [szpunar-2004] |
| **R9** All soundscapes match in integrated loudness | Standard practice [ebu-r128-2023]. The target is taste |
| **R10** Silence is offered as an equal option | Evidence [cheah-2022], [jahncke-2016] |
| **R11** The product makes no claim about focus, output, ADHD or brainwaves | Evidence, all of the above |
| **R12** Chords avoid the lowest and highest registers; low notes are widely spaced | Evidence for register [eerola-2022]. Inference for spacing |

## What nobody has tested

No source studied programmers with generated audio, sessions of 60 to 120
minutes, code reading, or gradual change such as slow filter movement. These gaps
cover almost everything Seijaku does. Our designs are informed guesses that still
need listening tests, ideally blinded and compared with silence.
