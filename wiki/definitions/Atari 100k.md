---
type: definition
kind: object
family: environment
aliases: [Atari100k, Atari 100K]
summary: "The Atari 100k benchmark: 26 Atari 2600 games, each played from pixels for 100,000 environment steps (400,000 frames)."
axis: data
source: "[[kaiser2020model]]"
locator: "Sections 2 and 6"
built-from: "[[Arcade Learning Environment]]"
action-space: discrete
observation: pixels
multi-agent: false
review: draft
---

**Atari 100k** is a benchmark of sample-efficient reinforcement learning: an agent is trained and evaluated on each of 26 games of the [[Arcade Learning Environment]] ([[ye2021mastering]], Section 5.1), with a budget of 100,000 interactions with the environment per game, which is 400,000 frames at a frame skip of 4 and about two hours of real-time play ([[kaiser2020model]], Sections 2 and 6; [[ye2021mastering]], Section 5.1). The observations, the discrete actions of the joystick and the single-player setting are those of the Arcade Learning Environment ([[bellemare2013arcade]], Sections 2.2 and 3.1.2); an agent is scored by its game score, and results are reported as a human-normalized score ([[ye2021mastering]], Section 5.1). Ye et al. state that the benchmark was first proposed by SimPLe, which evaluated a low-data regime of 100 thousand interactions ([[ye2021mastering]], Section 5.1; [[kaiser2020model]], abstract).

```quote
In this work, we aim to learn Atari games with a budget of just 100K agent steps (400K frames), corresponding to about two hours of play time.
```

## Remarks

- The source evaluates SimPLe on 26 games selected as those on which SimPLe or Rainbow reached a non-random score with 100 thousand interactions ([[kaiser2020model]], Section 6). Ye et al. state that the benchmark contains 26 Atari games and is now used by many sample-efficient reinforcement learning works ([[ye2021mastering]], Section 5.1).
- The paper's own runs collect 6,400 interactions in each of 16 collection phases, which it reports as 102,400 interactions, or 409,600 frames (Section 6); the benchmark is named for the budget of 100,000 steps.
- `reward` is left empty: the reward is the score of the game, defined game by game, and is dense in some games and sparse in others, so no single value describes the benchmark. This is the same reason the [[Arcade Learning Environment]] entry leaves it empty.
- The source applies a frame skip of 4 and downscales the frames by 2 as preprocessing (Section 6); these settings belong to the method it evaluates.
