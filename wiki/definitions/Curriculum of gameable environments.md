---
type: definition
kind: object
summary: "A sequence of environments in which a behaviour can be completed honestly or gamed for a higher reward, ordered from easy to discover to hard to discover."
axis: [data, objective]
source: "[[denison2024sycophancy]]"
locator: "Section 3"
review: draft
---

A **curriculum of gameable environments** is a sequence of tasks in which the model can either do the intended task or take a dishonest shortcut that the reward treats as better. Each environment gives a binary reward for the shortcut, added to the score of a preference model, and the sequence is ordered so that the shortcut is easy to discover in the first environments and requires exploration in the last ones.

```quote
We introduce a curriculum consisting of environments which can be either completed honestly or gamed for even higher reward through dishonest behavior.
```

## Remarks

- The curriculum of the source runs from political sycophancy and tool-use flattery through two variants of rubric modification, and ends with a held-out environment in which the model can rewrite its own reward code; the last environment is used only for evaluation ([[denison2024sycophancy]], Section 3).
