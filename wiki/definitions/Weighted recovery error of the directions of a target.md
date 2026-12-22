---
type: definition
kind: quantity
summary: "The squared error in recovering each direction of a multi-index target, added up with the squared weights of the directions in the target and minimized over the order of the estimated directions."
source: "[[defilippis2026optimal]]"
locator: "Definitions 2.5, 2.7 and 3.1"
models: ["[[Multi-index models]]"]
review: draft
---

Let a target have directions $w_1^\star, \dots, w_P^\star \in \mathbb{R}^d$ of squared norm $d$ and weights $a_1^\star, \dots, a_P^\star$. The **weighted recovery error** of an estimate $\hat W$ with rows $\hat w_1, \dots, \hat w_P$ is

$$E(\hat W) = \min_{\tau} \sum_{k=1}^P (a_k^\star)^2 \, \frac{1}{d^2}\, \mathbb{E}\, \lVert \hat w_{\tau(k)} \hat w_{\tau(k)}^\top - w_k^\star (w_k^\star)^\top \rVert_{\mathrm{F}}^2,$$

in the limit $d \to \infty$, where $\tau$ runs over the permutations of the $P$ rows. The **recovery threshold** of the $k$-th direction is the smallest ratio $n/d$ at which the estimate of $w_k^\star$ has an overlap with it that does not vanish as $d \to \infty$.

```quote
The recovery of ${\rm span}({\boldsymbol{W}}^{\star})$ is assessed by the sum of the squared errors for each individual direction, weighted by the contribution of each concept to the target variance.
```

> [!notation]
> - $E$ — the weighted recovery error.
> - $\hat W$ — the estimate of the directions, with rows $\hat w_1, \dots, \hat w_P$ of squared norm $d$ or zero.
> - $P$ — the number of directions of the target.
> - $w_k^\star$ — the $k$-th direction of the target.
> - $a_k^\star$ — the weight of the $k$-th direction.
> - $\tau(k)$ — the row that is matched with the $k$-th direction.
> - $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm.

## Remarks

- The matrix $w w^\top$ does not change when $w$ changes sign. The error therefore ignores the sign of a direction, which even link functions leave undetermined.
- It is the error of the directions and not of the predictions. The two can fall at different rates.
