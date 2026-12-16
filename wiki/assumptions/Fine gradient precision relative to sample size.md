---
type: assumption
summary: "The gradient precision is finer than one over eight times the sample size."
axis: [algorithm, regime]
source: "[[abbe2021power]]"
locator: "Theorem 3a"
review: draft
---

The gradient precision $\rho>0$ and the sample size $n$ satisfy

$$\rho<\frac{1}{8n}.$$

```quote
For all $m$ and $\rho<1/(8m)$ and for all $r$, it holds that

$${\mathsf{fbGD}}(T^{\prime}=O(mn),{\bm{\rho}},{\bm{m}^{\prime}}=m,p^{\prime},r^{\prime})\penalty\ \preceq_{0}\penalty\ {\mathsf{PAC}}(m,r)\,.$$

where $p^{\prime}=r+O(mn)$ and $r^{\prime}=r$.
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.

## Remarks

- The source writes the sample size as `m`; this note writes $n$.
- This is the fine-precision condition under which [[abbe2021power]] shows that full-batch descent on a fixed sample can simulate every sample-based method (Theorem 3a). The number of bits of precision required is logarithmic in the sample size.
