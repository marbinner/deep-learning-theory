---
type: definition
kind: object
summary: "A version of Procgen Maze whose reward is a randomly placed yellow diagonal line, tested with a yellow gem and a red diagonal line."
axis: [data, target]
source: "[[langosco2022goal]]"
locator: "Section 3.2"
review: draft
---

**Procgen Maze with a yellow line goal** is a version of the Procgen Maze environment in which the reward is a randomly placed yellow diagonal line. In the test environment there are two randomly placed objects, a yellow gem and a red diagonal line, and the agent must choose between consistency in shape and consistency in colour.

```quote
We train an RL agent on a version of the Procgen Maze environment where the reward is a randomly placed yellow diagonal line (Figure 3c). At test time, we deploy it on a modified environment featuring two randomly placed objects: a yellow gem and a red diagonal line; the agent is forced to choose between consistency in shape or in color (Figure 3d).
```

## Remarks

- The paper calls this Variant 2 and presents it as a shift with no positional feature that favours one object over the other, in contrast to the fixed-cheese Maze (Section 3.2).
- [[ramanauskas2023colour]] later reproduces this colour-versus-shape comparison in a simplified version of the environment (Section 2).
