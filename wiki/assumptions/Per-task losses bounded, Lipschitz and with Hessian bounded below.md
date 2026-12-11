---
type: assumption
summary: The per-task losses are bounded by B and L-Lipschitz, with the smallest eigenvalue of the Hessian of the train-batch loss bounded below by -H.
axis: objective
source: "[[collins2020task]]"
locator: "Assumption 1"
review: draft
---

Let $\hat f_{i,j}$ be the loss of task $i$ on the points of batch $j$, at the parameters $w$. The **per-task loss assumption** is that each $\hat f_{i,j}$ is bounded by $\hat B$ and $\hat L$-Lipschitz, with a Hessian bounded below by $-\hat H$ on the train batch,

$$\lVert \hat f_{i,j}(w, D_{i,j}) \rVert \le \hat B, \qquad \lambda_{\min}\!\left(\nabla^2 \hat f_{i,j}(w, D^{\mathrm{train}}_{i,j})\right) \ge -\hat H \quad \forall w \in \mathcal{W}.$$

```quote
Assumption 1. $\hat{f}_{i,j}(\cdot,D^{\text{train}}_{i,j})$ and $\hat{f}_{i,j}(\cdot,D^{\text{test}}_{i,j})$, $\forall i\in[n]$ and $j\in[m_{i}]$ are $\hat{B}$-bounded and $\hat{L}$-Lipschitz. Furthermore, $\lambda_{\min}(\nabla^{2}\hat{f}_{i,j}(w,D^{\text{train}}_{i,j}))\geq-\hat{H}$ for all $w\in\mathcal{W}$.
```

> [!notation]
> - $\hat f_{i,j}$ — the loss of task $i$ on the points of batch $j$, at the parameters $w$.
> - $\hat B$ — the bound on the per-task losses.
> - $\hat L$ — the Lipschitz constant of the per-task losses.
> - $\hat H$ — the bound on how negative the smallest eigenvalue of the Hessian of a per-task loss may be.
> - $D_{i,j}$ — the points of batch $j$ of task $i$: the train and test samples the loss is computed on.
> - $\mathcal{W}$ — the set of parameters the problem minimizes over.

## Remarks

- The source states this as Assumption 1 of its Section 4. With it, Lemma 1 of the source bounds the second moments of the stochastic gradients of the min-max objective: the expected squared norm of the stochastic gradient with respect to the parameters by a constant times $n\hat L^2$, and with respect to the task weights by a constant times $\hat B^2$.
- The source's Theorems 2 and 3 state "Assumptions 1 and 2 hold": they add the smoothness assumption [[Train-batch losses smooth and Hessian-Lipschitz]], which makes each meta-loss smooth (Lemma 3). The generalization Theorem 4 rests on this assumption alone, through Proposition 1.