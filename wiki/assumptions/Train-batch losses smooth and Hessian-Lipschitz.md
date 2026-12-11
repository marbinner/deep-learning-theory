---
type: assumption
summary: The loss of each task on its train batch is M-smooth and rho-Hessian-Lipschitz.
axis: objective
source: "[[collins2020task]]"
locator: "Assumption 2"
review: draft
---

Let $\hat f_{i,j}$ be the loss of task $i$ on the points of batch $j$, at the parameters $w$. The **train-batch smoothness assumption** is that the loss on the train batch is $\hat M$-smooth and $\hat\rho$-Hessian-Lipschitz.

```quote
Assumption 2. $\hat{f}_{i,j}(\cdot,D^{\text{train}}_{i,j})$, for all $j\in[m_{i}]$, is $\hat{M}$-smooth and $\hat{\rho}$-Hessian-Lipschitz.
```

> [!notation]
> - $\hat f_{i,j}$ — the loss of task $i$ on the points of batch $j$, at the parameters $w$.
> - $\hat M$ — the smoothness of the train-batch losses: the Lipschitz constant of their gradients.
> - $\hat\rho$ — the bound on how much the Hessian of a train-batch loss may change.

## Remarks

- The source states this as Assumption 2 of its Section 4. Together with [[Per-task losses bounded, Lipschitz and with Hessian bounded below]], it makes each meta-loss smooth (Lemma 3 of the source), which its Theorems 2 and 3 use, and transfers strong convexity of the per-task test losses to each meta-loss (Lemma 2, used by the convex Theorem 1).
- The source's Lemma 2 adds that the inner step size is smaller than $1/\hat M$; it is a condition of the lemma, not part of the assumption.