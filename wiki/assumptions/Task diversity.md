---
type: assumption
summary: The training tasks cover the shared representation, so the worst-case error on a new task is controlled by the average error on the training tasks.
axis: target
source: "[[tripuraneni2020theory]]"
locator: "Definition 3"
review: draft
---

The $T$ training tasks are **$(\nu,\varepsilon)$-diverse** over the class of new tasks when, for every representation $g'$, the worst-case difference between $g'$ and the true representation $g^\star$ on a new task is at most $1/\nu$ times their task-averaged difference over the $T$ training tasks, plus $\varepsilon$. The parameter $\nu > 0$ measures how well the training tasks cover the directions of the shared representation.

```quote
For a function class $\mathcal{F}$, we say $t$ functions $\mathbf{f}=(f_{1},\ldots,f_{t})$ are $(\nu,\epsilon)$-diverse over $\mathcal{F}_{0}$ for a representation $\mathbf{h}$, if uniformly for all $\mathbf{h}^{\prime}\in\mathcal{H}$, [...] $d_{\mathcal{F},\mathcal{F}_{0}}(\mathbf{h}^{\prime};\mathbf{h})\leq\bar{d}_{\mathcal{F},\mathbf{f}}(\mathbf{h}^{\prime};\mathbf{h})/\nu+\epsilon$.
```

> [!notation]
> - $g$ — the shared representation.
> - $\nu$ — the task diversity: how well the training tasks cover the shared representation.
> - $\varepsilon$ — the additive error allowed in the diversity condition.
> - $g^\star$ — the true shared representation.
> - $T$ — the number of training tasks.

## Remarks

- The source writes the number of tasks as `t` and the representation as `h`. This note writes $T$ and $g$, because the wiki uses $t$ for time.
- The source defines the two differences in its Definitions 1 and 2: the task-averaged difference is the average over the training tasks of the excess loss of the best task function through the candidate representation, and the worst-case difference is the same quantity over an arbitrary new task. The formula in the quote states the condition in those terms.
- Training tasks that are all similar cover only a slice of the representation, and then $\nu$ is small and the bound of [[Task diversity makes the sample complexity of a new task depend only on its task-specific class]] is weak.