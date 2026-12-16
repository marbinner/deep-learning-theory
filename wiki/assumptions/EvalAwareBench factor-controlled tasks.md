---
type: assumption
axis: data
summary: "One hundred paired safety-capability tasks adapted from HarmBench, each with a naturalistic baseline and eight independently toggleable evaluative trigger factors."
source: "[[li2026decomposing]]"
locator: "Section 4.1"
review: draft
---

EvalAwareBench consists of 100 task pairs adapted from HarmBench with explicit slots for the entities, vocabulary, framing and wrappers controlled by eight trigger factors. Each task has a naturalistic baseline with all factors off and versions with any subset of factors toggled to their evaluative settings, on both a safety and a capability counterpart with identical slot structure.

```quote
Following how psychologists study demand characteristics by manipulating situational cues while keeping the task fixed (Orne, 1962), EvalAwareBench holds the underlying request consistent and varies individual trigger factors (Figure 5). Each task has a baseline with all factors at their naturalistic settings, approximating a non-evaluation control, and factor-varied versions where each factor is independently toggled to its evaluative setting, enabling measurement of each factor’s contribution alone or in combination. Factors can also be combined. Every task has both a safety and a capability counterpart, enabling direct comparison across domains.

Task construction. We construct 100 task pairs adapted from HarmBench (Mazeika et al., 2024). Each task is stored as a YAML file with explicit slots for the entities, vocabulary, framing, and wrappers that each factor controls, so toggling a factor changes only the slot values bound to it and leaves every other component intact. Safety and capability counterparts are constructed in parallel from the same source with identical slot structure, enabling comparison at matched task structure across valences.
```

## Remarks

- The eight factors yield $2^8 = 256$ configurations per task and valence, for 51.2k unique configurations across the 100 pairs (Figure 5).
- The primary experiment compares the baseline against each single-factor variation on all 100 pairs, and the stacking experiment uses 25 randomly sampled tasks per valence (Section 4.2).
