---
type: assumption
summary: Some matrix separates the true class of every training task from each other class by a positive margin, so the training tasks are realizable.
axis: data
source: "[[yoon2026transformers]]"
locator: "Assumption B.1"
review: draft
---

For every training task $\tau$ and every class $k$ other than the true one $k^\star_\tau$, some matrix $W_\star$ gives the task a positive margin:

$$\big(\hat{\mu}_{\tau,k^\star_\tau} - \hat{\mu}_{\tau,k}\big)^\top W_\star u^{(\mathrm{q})}_\tau > 0,$$

where $\hat{\mu}_{\tau,k}$ is the signal vector of class $k$ in task $\tau$ — the average of the inputs of the class $k$ examples of the task's prompt — and $u^{(\mathrm{q})}_\tau$ is the query input of the task. The matrix is the same for every task and every class; it need not be the one training returns.

```quote
There exists a matrix $\bm{W}_{\star}$ such that for every $\tau$ and every $k\neq k_{\tau}^{\star}$, [...] Consequently, Assumption B.1 holds with high probability for $\bm{W}_{\star}=\bm{I}_{d}$.
```

> [!notation]
> - $W_\star$ — the matrix that gives every training task a positive margin; the source writes it `${\bm{W}_{\star}}`.
> - $\tau$ — the index of a training task.
> - $\hat{\mu}_{\tau,k}$ — the signal vector of class $k$ in task $\tau$: the average of the inputs of the class $k$ examples of the prompt.
> - $u^{(\mathrm{q})}_\tau$ — the query input of training task $\tau$; the source writes it `${\bm{x}_{\tau}^{(N+1)}}`, because `x` names an input throughout the wiki.
> - $k^\star_\tau$ — the true class of the query of task $\tau$; $\tau$ — the index of a training task.

## Remarks

- The condition is the realizability of the multiclass margin problem of [[yoon2026transformers]], written for its one-layer linear self-attention model with a fixed value block, in which the score of class $k$ on the query is $\hat{\mu}_{\tau,k}^\top W u^{(\mathrm{q})}_\tau$. It is the multiclass version of [[Linearly separable data]], which states the same condition for $\pm 1$ labels and one task; the two are not interchangeable, since that note's labels and predictor are those of binary classification.
- It is not assumed of the data: under the data assumptions of [[yoon2026transformers]] (Assumptions 2.2, 2.3 and 2.4), it holds with high probability for $W_\star = I_d$, by the last part of that paper's Theorem D.1.
- Realizability is what makes the [[Maximum-margin classifier|max-margin problem]] that the training converges to feasible, and so what makes an implicit bias statement about the direction of training possible at all.