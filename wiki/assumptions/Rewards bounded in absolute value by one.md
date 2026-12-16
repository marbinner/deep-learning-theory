---
type: assumption
summary: The reward at every step of every trajectory satisfies the absolute bound of one almost surely.
axis: target
source: "[[lin2023transformers]]"
locator: "Theorem 6"
review: draft
---

The reward at every step $t\in[T]$ of every trajectory satisfies $|r_t|\le 1$ almost surely. The condition bounds the target's scale; it is used in the source's bound on the difference of expected cumulative rewards.

```quote
Further assume that $|{r}_{t}|\leq 1$ almost surely. Then with probability at least $1-\delta$, the difference of the expected cumulative rewards between ${\mathsf{Alg}}_{\widehat{\theta}}$ and $\overline{\mathsf{Alg}}_{E}$ satisfies
```

> [!notation]
> - $r_t$ — the reward at step $t$ of a trajectory.
> - $T$ — the number of steps of a trajectory.

## Remarks

- The source's first bound, on the expected Hellinger distance between the learned algorithm and the reduced expert algorithm, does not use this reward bound; the reward bound is added for the second bound, on the expected cumulative reward gap.
- The source writes the bound as `|r_t|\le 1`; this condition is the target-scale condition of the theorem on [[Supervised pretraining imitates the reduced expert algorithm with a reward gap bounded by covering number and distribution ratio]].
