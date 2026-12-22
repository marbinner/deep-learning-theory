---
type: assumption
summary: "The label is the sum of the network's own even activation applied to the projections of the input on a set of orthonormal directions, without noise."
axis: target
source: "[[zhou2026learning]]"
locator: "Eq. (1), Section 2"
review: draft
---

The label is $f^\star(x) = \sum_{k=1}^{r} \varphi(v_k^\top x)$ for orthonormal directions $v_1, \dots, v_r \in \mathbb{R}^d$ and the activation $\varphi$ of the network that is trained. There is no label noise.

```quote
We consider Gaussian data ${\bm{x}}\sim N({\bm{0}},{\bm{I}}_{d})$ and the orthogonal multi-index target [...] where the target directions $\{{\bm{w}}_{j}^{*}\}_{j=1}^{r}$ are orthonormal.
```

> [!notation]
> - $v_k$ — direction $k$ of the target, a unit vector.
> - $r$ — the number of directions of the target.

## Remarks

- For Gaussian inputs the target has a mean, a quadratic part and parts of higher even degree. The quadratic part is $\sum_k (v_k^\top x)^2$ up to constants, and it depends on the span of the directions only. The higher parts tell them apart.
- [[Orthogonal multi-index target]] is a related condition in which the target has no mean.
