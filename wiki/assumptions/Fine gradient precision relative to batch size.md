---
type: assumption
summary: "The gradient precision is finer than one over eight times the mini-batch size."
axis: [algorithm, regime]
source: "[[abbe2021power]]"
locator: "Theorem 1a"
review: draft
---

The gradient precision $\rho>0$ and the mini-batch size $B$ satisfy

$$\rho<\frac{1}{8B}.$$

For the neural-network version of the simulation the source also requires $\rho<1/12$ (Theorem 1a).

```quote
For all $b$ and $\rho<1/(8b)$, and for all $m,r,\delta$,
it holds that

$${\mathsf{bSGD}}(T^{\prime}=O({mn}/{\delta}),{\bm{\rho}},{\bm{b}},p^{\prime}=r+O(T^{\prime}(n+\log b)),r^{\prime})\penalty\ \preceq_{\delta}\penalty\ {\mathsf{PAC}}(m,r)\,.$$
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.

## Remarks

- The source writes the batch size as `b`; this note writes $B$.
- This is the fine-precision condition under which [[abbe2021power]] shows that mini-batch descent can simulate every sample-based method (Theorem 1a).
