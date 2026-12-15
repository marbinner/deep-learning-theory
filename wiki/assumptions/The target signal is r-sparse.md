---
type: assumption
summary: The target signal to be recovered from linear measurements has at most r nonzero coordinates.
axis: target
source: "[[kutyniok2013theory]]"
locator: "Definition 2.1"
review: draft
---

The target signal $\theta^\star \in \mathbb{R}^d$ has at most $r$ nonzero coordinates: there is a set of at most $r$ indices outside which every coordinate of $\theta^\star$ is zero.

```quote
A vector $x=(x_{i})_{i=1}^{n}\in\mathbb{R}^{n}$ is called $k$-sparse,
if

$$\|x\|_{0}=\#\{i:x_{i}\neq 0\}\leq k.$$

The set of all $k$-sparse vectors is denoted by $\Sigma_{k}$.
```

> [!notation]
> - $r$ — the number of nonzero coordinates of the target.

## Remarks

- The source writes the sparsity as `k` and the dimension as `n`; this wiki writes them $r$ and $d$.
- The assumption says nothing about how many measurements are taken or which coordinates are nonzero. The results on this page state the conditions on the measurement matrix and the number of measurements separately.
