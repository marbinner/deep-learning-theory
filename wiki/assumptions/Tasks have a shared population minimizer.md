---
type: assumption
summary: All tasks in the sequence have a common population minimizer.
axis: target
source: "[[peng2023ideal]]"
locator: "Assumption 2"
review: draft
---

There is a parameter vector that minimizes the population risk of every task at once: if $\mathcal{G}_\tau^\star$ is the set of minimizers of task $\tau$'s expected loss over its population distribution, then $\bigcap_{\tau\in\{1,\dots,T\}}\mathcal{G}_\tau^\star\neq\varnothing$.

```quote
To proceed, we need the assumption of shared multitask model and the Ideal Continual Learner (without $\dagger$):

#### Assumption 2 (Shared Multitask Model) .

$\cap_{t=1}^{T}\mathcal{G}^{*}_{t}\neq\varnothing$.
```

> [!notation]
> - $\mathcal{G}_\tau^\star$ — the set of minimizers of task $\tau$'s population expected loss; the source writes it `\mathcal{G}^{*}_{t}`.
> - $T$ — the number of tasks.
> - $\tau$ — a task index; the source writes it `t`.

## Remarks

- This is the population version of the source's Assumption 1, which requires a nonempty intersection of the empirical minimizer sets. A learner need not be given the intersection; the assumption says it is nonempty.
- The condition restricts the targets and losses of the tasks; it does not constrain how the data distributions or input subspaces are related across tasks.
