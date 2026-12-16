---
type: assumption
summary: "Task vectors are sampled uniformly from the unit sphere of the feature dimension, rather than from a data-dependent distribution."
axis: target
source: "[[bendib2026improving]]"
locator: "Section 4.1"
review: draft
---

Task vectors $\zeta$ are drawn uniformly from the unit sphere $\mathbb{S}^{m-1}$ of the $m$-dimensional feature space, so that every direction is equally likely regardless of the behavioral space of the environment.

```quote
Since we are training a task-conditioned policy, the goal is to learn $\pi^{\star}(.|z)=\arg\max_{\pi\in\Pi}J(\pi,z),\forall z\in\mathbb{S}^{d-1}$. A critical requirement for learning $\pi^{\star}$ is that the expected return $J(\pi,z)$ must vary sufficiently over the policy space to distinguish better policies from worse ones. We measure this variation as the variance of expected returns across different policies for a given task. We show that uniform task sampling in high dimensions makes this performance variation vanish.
```

> [!notation]
> - $\zeta$ — a task vector drawn uniformly from $\mathbb{S}^{m-1}$.

## Remarks

- The source writes the task vector as `z` and samples it from `Unif(S^{d-1})`.
