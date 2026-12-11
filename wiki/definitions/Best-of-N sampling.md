---
type: definition
kind: procedure
family: rl-algorithm
summary: "The highest-scoring of N samples under a reward model."
axis: algorithm
source: "[[wu2025inference]]"
locator: "Section 3.1"
approach:
on-policy:
value-function:
world-model:
trust-region:
baseline:
action-space:
review: draft
---

**Best-of-$N$ sampling** draws $N$ candidate solutions for one problem from a language model and returns the one with the highest score under a reward model. The reward model, not a check of correctness, decides which candidate is kept.

```quote
best-of-$n$. This strategy, also known as rejection sampling, generates a set of candidates and chooses the one with the highest score given by the reward model.
```

> [!notation]
> - $N$ — the number of candidate solutions drawn for one problem.

## Remarks

- The paper calls the procedure rejection sampling as well ([[wu2025inference]], Section 3.1); another paper calls the same baseline best-of-N sampling and samples the candidates in parallel ([[snell2024scaling]], Section 2).
- The procedure uses the reward model only to rank candidates that already exist; a process reward model scores steps and can guide a search that generates further candidates, which is a different procedure ([[snell2024scaling]], Section 2).
- The properties of the catalogue are left empty here: the sources define what the procedure does, and say nothing about how a candidate is scored beyond the reward model that does it.
