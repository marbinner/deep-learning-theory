---
type: assumption
summary: Each task of the sequence is fitted exactly — to a global minimizer of its own objective — but only inside the feasible set that the earlier tasks have left, so the feasible set shrinks task by task.
axis: algorithm
source: "[[peng2023ideal]]"
locator: "Definition 1, Eq. (2), Section 2.2"
review: draft
---

The tasks arrive in the order $1,\dots,T$. The learner starts from the whole hypothesis space $\mathcal{W}$ and, for each task $t$, selects the parameters inside the feasible set $\mathcal{K}_{t-1}$ left by the previous tasks, at a global minimizer of that task's objective $F_t$ over $\mathcal{K}_{t-1}$:

$$\mathcal{K}_t \leftarrow \arg\min_{w\in\mathcal{K}_{t-1}} F_t(w;D_t),\qquad \mathcal{K}_0:=\mathcal{W},$$

so the feasible set $\mathcal{K}_t$ never grows. Nothing is assumed about how the minimization is carried out: the condition is about the estimator the learner holds after each task, not about the iterates of an optimizer. The condition restricts only the algorithm: what the objectives are, and what the feasible set is made of, are free.

> [!notation]
> - $T$ — the number of tasks in the sequence.
> - $\mathcal{W}$ — the hypothesis space of parameter vectors $w$ shared by all tasks; the source writes it `\mathcal{W}\subset\mathbb{R}^{n}`.
> - $D_t$ — the dataset of task $t$.
> - $F_t$ — the empirical objective of task $t$ on the dataset $D_t$.
> - $\mathcal{K}_t$ — the set of parameters the ideal continual learner may still move in after task $t$; the source writes it `\mathcal{K}_t`.

```quote
With $\mathcal{K}_{0}:=\mathcal{W}$, $\ICL^{\dagger}$ is an algorithm that solves the following program sequentially for $t=1,2,\dots,T$:

$\displaystyle\mathcal{K}_{t}\leftarrow\mathop{\rm argmin}_{\bm{w}\in\mathcal{K}_{t-1}}L_{t}(\bm{w};D_{t}).$

(2)
```

## Remarks

- The source's own remark (Section 2.2) is that recursion (2) asks a great deal: computing the whole set $\mathcal{K}_1$ of global minimizers is already hard, let alone constraining over it recursively, which is why the source calls the learner "ideal" and not realizable at the current stage of research. The condition records what the recursion assumes of the algorithm, not that any algorithm meets it.
- This is the same condition as [[Exact minimizer of the training objective]] read task by task inside a shrinking feasible set: the source's Eq. (2) is, in the words of its Section 4, a constrained empirical risk minimization problem.
- The condition is what makes the sufficiency result of [[Peng's ideal learner never forgets when the tasks share a minimizer]] hold by design: each task is fitted exactly, and only inside the settings that already fit all the earlier ones.