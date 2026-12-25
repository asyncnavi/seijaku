# Debugging

**Activity.** Incidents, race conditions, logs and unfamiliar code.

**What we can say.** This is the only category with controlled programmer data,
and that data concerns speech noise and not music. Loud speech noise reduced
fault fixing [romano-2018]. The replication found the effect in the first 30
minutes and not significantly over 60 [romano-2020]. Confidence that speech-like
sound is bad for debugging: **moderate to low**. Confidence that any soundscape
improves it: **very low**.

## Findings that shape the design

| Finding | Consequence |
|---|---|
| Fault fixing was the noise-sensitive programming task [romano-2018] | The strictest limits on events |
| Continuous change disrupts ordered recall [bell-2019] | Following an execution path plausibly uses ordered memory, so pitch stays almost still. This is an inference |
| Level change alone generally did not disrupt recall [ellermeier-2014] | Movement comes from slow level change, not pitch |
| Fast or deep modulation annoys [virjonen-2019] | That movement stays slow and shallow |
| A repeated tone did not disrupt problem solving [marsh-2021] | A regular, unchanging pulse is allowed in one soundscape |
| Audible high tones in quiet noise annoy, 50 and 110 Hz did not [hongisto-2018] | Steady tones stay low and soft |

## Against our own hypothesis

"Calm alertness" assumes a known target level of arousal. None exists
[corbett-2015]. We can aim for sound that is neither sleepy nor pressing, but that
is a listening judgement. During an incident, people also need to hear
colleagues. Workers rejected masking partly for that reason [vassie-2017], so the
interface needs an immediate stop.
