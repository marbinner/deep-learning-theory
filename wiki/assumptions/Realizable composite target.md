---
type: assumption
summary: The true shared representation and every true task function lie in the function classes over which the two stages optimize.
axis: target
source: "[[tripuraneni2020theory]]"
locator: "Assumption 2"
review: draft
---

The true representation $g^\star$ lies in the class $\mathcal{G}$, and every true task function $f_j^\star$, for the training tasks and the new task, lies in the class $\mathcal{F}$.

```quote
The true representation $\mathbf{h}^{\star}$ is contained in $\mathcal{H}$. Additionally, the true task specific functions $f^{\star}_{j}$ are contained in $\mathcal{F}$ for both the training tasks and new test task (i.e., for any $j\in[t]\cup\{0\}$).
```

> [!notation]
> - $\mathcal{G}$ — the function class of shared representations.
> - $g$ — the shared representation.
> - $g^\star$ — the true shared representation.

## Remarks

- The source writes the class of representations as `\mathcal{H}`. This note writes it $\mathcal{G}$, because the wiki uses $\mathcal{H}$ for a reproducing kernel Hilbert space.
- The condition is the realizability assumption of the source: the two-stage procedure optimizes over classes that contain the true composite, so the only error is estimation error.