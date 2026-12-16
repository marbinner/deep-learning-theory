---
type: assumption
summary: The product of the weight matrices of the linear head has condition number at most c3.
axis: trajectory
source: "[[jacot2024wide]]"
locator: "Theorem 3.1"
review: draft
---

Let $W_{L:L_1+1} = W^{(L)}\cdots W^{(L_1+1)}$ be the product of the weight matrices of the linear head. Its condition number, the ratio of largest to smallest non-zero singular value, is at most $c_3$:

$$\kappa(W_{L:L_1+1}) \le c_3 .$$

```quote
If we additionally assume that the linear part of the network is not too ill-conditioned, i.e., $\kappa(W_{L:L_{1}+1})\leq c_{3}$, then
```

> [!notation]
> - $\kappa$ — the condition number of a matrix, the ratio of its largest to smallest non-zero singular value.
> - $c_3$ — the bound on the condition number of the linear head.
> - $L_1$ — the number of nonlinear layers before the linear head.

## Remarks

- This extra condition in Theorem 3.1 of [[jacot2024wide]] is what turns the bound on within-class variability into bounds on the conditioning of the class means and of the last weight matrix, and hence into NC2 and NC3.
