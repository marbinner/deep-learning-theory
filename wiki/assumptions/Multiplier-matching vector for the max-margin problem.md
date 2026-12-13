---
type: assumption
summary: One vector matches the multipliers that gradient descent induces on the constraints of the max-margin problem, so that the descent direction is the max-margin direction.
axis: algorithm
source: "[[yoon2026transformers]]"
locator: "Assumption B.2"
review: draft
---

Let $\hat{w}$ be the vectorized form of the solution of the multiclass max-margin problem of [[yoon2026transformers]], let $\mathcal{S}_k$ be the set of training tasks on which the margin constraint of class $k$ is active at $\hat{w}$ — the support of the problem — and let $\tilde{f}_{\tau,k}$ be the margin feature of class $k$ in task $\tau$, the difference of the margin features of the true class and of class $k$. The condition asks for a single vector $\tilde{w}$ in the space of the parameters such that, for every class $k$ and every task $\tau$ in its support,

$$\frac{\eta}{\mathrm{N}}\exp\big(-\tilde{w}^\top \tilde{f}_{\tau,k}\big) = \alpha_{\tau,k},$$

where $\eta$ is the step size, $\mathrm{N}$ the number of training tasks and $\alpha_{\tau,k}$ the multiplier of the constraint of class $k$ in task $\tau$ in the max-margin problem.

```quote
There exists a vector $\tilde{\bm{w}}\in\mathbb{R}^{d^{2}}$ which satisfies: [...] This assumption ensures the existence of a parameter vector that matches the effective weights induced by gradient descent dynamics. Similar assumptions play a crucial role in the analysis of implicit bias in prior works (Theorem 7 of Soudry et al. [2018], Assumption 4.1 of Ravi et al. [2024]).
```

> [!notation]
> - $\tilde{w}$ — the vector that matches the multipliers of the max-margin problem.
> - $\tau$ — the index of a training task.
> - $\tilde{f}_{\tau,k}$ — the margin feature of class $k$ in task $\tau$: the difference of the margin feature of the true class and of the feature of class $k$, applied to the query input of the task.
> - $\mathcal{S}_k$ — the support of the max-margin problem at class $k$: the tasks on which the margin constraint of class $k$ is active.
> - $\alpha_{\tau,k}$ — the multiplier of the constraint of class $k$ in task $\tau$; $\hat{w}$ — the vectorized max-margin solution.
> - $\mathrm{N}$ — the number of training tasks; $\eta$ — the step size; $\tau$ — the index of a training task.

## Remarks

- The condition is the standard one of the implicit bias literature, as the source says: Theorem 7 of [[soudry2018implicit]] establishes it for almost all binary datasets, and the paper of Ravi, Scott, Soudry and Wang (2024) provides empirical results on existence (its Appendix H); that paper has no note here. The source's version is milder in that the matching vector lives in the $d^2$-dimensional space of the parameters rather than in the $dK$-dimensional space of the per-class vectors of the earlier work, which gives it more degrees of freedom and the same number of equations.
- It is verified only numerically here: the source examines the existence of such a vector for its synthetic data in Appendix B.1.1 of [[yoon2026transformers]], and states no general existence theorem for this model.
- It is a condition on the algorithm and the objective together, through the step size and the multipliers; a statement under it describes the limiting direction of training, not training after a finite number of steps.