---
type: definition
kind: quantity
summary: "The gap between the best value the maximizer can reach at the current parameters and the best value the minimizer can reach at the current task weights: how far a min-max solution is from optimal."
source: "[[collins2020task]]"
locator: "Section 4"
review: draft
---

For a min-max problem $\max_{p}\min_{w}\, \Phi(w, p)$ with the parameters $w$ and the weights $p$, the **duality gap** of the pair $(w, p)$ is

$$\max_{p'\in\Delta}\Phi(w,p')-\min_{w'\in\mathcal{W}}\Phi(w',p),$$

the value the maximizer can still gain by moving $p$ at fixed $w$, plus the value the minimizer can still gain by moving $w$ at fixed $p$. It is zero exactly at a saddle point, by strong duality.

```quote
The duality gap of the pair $(\tilde{w},\tilde{p})$ is defined as $\max_{p\in\Delta_{n}}\Phi(\tilde{w},p)-\min_{w\in\mathcal{W}}\Phi(w,\tilde{p})$. By strong duality, $(\tilde{w},\tilde{p})$ is optimal if and only if it has a duality gap of zero.
```

> [!notation]
> - $\Phi$ — the min-max meta-objective: the task weights $p$ average the per-task meta-losses $\hat F_i$.
> - $\hat F_i$ — the meta-loss of task $i$: the loss on its test batch after one inner-loop step on its train batch.
> - $\Delta$ — the probability simplex on the $M$ tasks: the set of task-weight vectors.
> - $M$ — the number of meta-training tasks.
> - $\mathcal{W}$ — the set of parameters the problem minimizes over.

## Remarks

- The source writes the duality gap with the tilde pair $(\tilde{w},\tilde{p})$; this note writes it for a general pair, because the statements of [[collins2020task]] apply it to the averaged iterates of its algorithm.
- In the meta-learning setting of [[collins2020task]], $w$ are the model parameters and $p$ the weights on the meta-training tasks, so the gap measures how far the algorithm is from a pair of parameters and task weights that no side can improve.