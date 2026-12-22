---
type: assumption
summary: "Every step reads a new observation of the same rank-one tensor, with new independent standard Gaussian noise in every entry."
axis: [data, target]
source: "[[benarous2022highdimensional]]"
locator: "Section 3.1"
models: ["[[Tensor PCA]]"]
review: draft
---

There is an unknown unit vector $v^\star \in \mathbb{R}^d$ and an order $k \ge 2$. At step $t$ the algorithm reads the tensor

$$M_t = \beta\,(v^\star)^{\otimes k} + Z_t ,$$

where the entries of $Z_t$ are independent standard Gaussian variables and the noise of different steps is independent.

```quote
Suppose that we are given i.i.d. samples of data of the form
[...]
where $W^{\ell}$ are i.i.d. copies of a $k$-tensor whose entries are i.i.d. standard Gaussians, $v\in\mathbb{R}^{n}$ is a unit vector, and $\lambda=\lambda_{n}>0$ is the signal-to-noise ratio.
```

> [!notation]
> - $v^\star$ — the planted unit vector.
> - $\beta$ — the signal-to-noise ratio of one copy.
> - $M_t$ — the tensor read at step $t$.
> - $Z_t$ — the noise of the tensor read at step $t$.

## Remarks

- This is not the usual problem of [[Tensor PCA]], in which one noisy tensor is given once and for all. A run of order $d$ steps reads order $d$ copies. The average of $n$ copies is one copy whose signal-to-noise ratio is larger by the factor $\sqrt n$.
- The noise of one copy is larger by a factor of order $\sqrt d$ than in the normalization of [[Spiked tensor model]].
- [[jagannath2026highdimensional]] uses a symmetric Gaussian tensor whose pairings with the rank-one tensors of $x$ and $x'$ have covariance $(x^\top x')^k$, as they do here (Example 3.1 there).
