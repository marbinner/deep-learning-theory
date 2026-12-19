---
type: assumption
summary: All tasks in the sequence have at least one global minimizer in common, so the intersection of their minimizer sets is nonempty.
axis: objective
source: "[[peng2023ideal]]"
locator: "Assumption 1, Section 2.1"
review: draft
---

The tasks $1,\dots,T$ each have a global minimizer set $\mathcal{G}_t$ of their objective over the shared hypothesis space, and the intersection of these sets is nonempty:

$$\bigcap_{t\in\{1,\dots,T\}}\mathcal{G}_t\neq\varnothing.$$

There is then one parameter vector that solves every task optimally, and a learner that moves through the tasks can reach it without leaving any earlier task's optimum. The source argues that without the condition continual learning without forgetting is infeasible, and that checking whether the intersection is empty is in general NP-hard even when every $\mathcal{G}_t$ is a simple polytope, the reason continual learning without forgetting is asserted to be NP-hard in general; the condition sidesteps that hardness ([[peng2023ideal]], Section 2.1). The source suggests it might be relaxed to approximate common minimizers but does not pursue this.

```quote
#### Assumption 1 (Shared Multitask Model † ) .

All tasks (1) share a common global minimizer, i.e., $\cap_{t=1}^{T}\mathcal{G}_{t}\neq\varnothing$.
```

> [!notation]
> - $T$ — the number of tasks in the sequence.
> - $\mathcal{G}_t$ — the set of global minimizers of task $t$'s objective over the shared hypothesis space; the source writes it `\mathcal{G}_{t}`.

## Remarks

- The condition speaks of the minimizers of the empirical objectives on the given datasets; [[peng2023ideal]] states a separate condition, Assumption 2, for the minimizers of the population losses, and notes that neither implies the other in general (Section 4).
- It restricts only the objectives of the tasks: the data, the architecture and the algorithm it is combined with are free, which is why the assumption is stated for the objectives alone.
