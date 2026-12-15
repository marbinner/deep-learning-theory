---
type: assumption
summary: The input is drawn from the standard Gaussian measure on R^d, and approximation errors are measured in L2 of that measure.
axis: data
source: "[[bortolotto2026depth]]"
locator: "Section 1"
review: draft
---

The input $x$ is drawn from the standard Gaussian measure $\gamma^{d}$ on $\mathbb{R}^{d}$, with one-dimensional marginal $\gamma=\mathcal{N}(0,1)$, and the approximation error of a function on $\mathbb{R}^{d}$ is its $L^{2}(\gamma^{d})$ norm.

```quote
Throughout, $\gamma$ denotes the one-dimensional standard Gaussian measure and $\gamma^{d}$ the standard Gaussian measure on $\mathbb{R}^{d}$.
```

> [!notation]
> - $\gamma$ — the one-dimensional standard Gaussian measure on $\mathbb{R}$, with $\gamma^{d}$ its $d$-fold product on $\mathbb{R}^{d}$.

## Remarks

- The measure is supported on the unbounded space $\mathbb{R}^d$, not on the unit cube, and the norm is an integral against this probability measure.
- The condition fixes the distribution of the inputs; it is independent of the target assumption on the radial sine function.
