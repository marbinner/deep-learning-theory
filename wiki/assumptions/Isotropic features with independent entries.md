---
type: assumption
summary: Each input has independent, identically distributed entries with mean zero, variance one and a finite moment of order slightly above four.
axis: data
source: "[[hastie2022surprises]]"
locator: "Theorem 1"
models: ["[[Linear regression]]"]
implies: ["[[Independent features with unit variance]]"]
review: draft
---

Each input $x \in \mathbb{R}^p$ has independent, identically distributed entries with mean zero, variance one, and a finite moment of order $4 + \delta$ for some $\delta > 0$.

```quote
Assume the model (1), (2), where $x\sim P_{x}$ has i.i.d. entries with zero mean, unit variance, and a finite moment of order $4+\eta$, for some $\eta>0$.
```

> [!notation]
> - $\delta$ — any positive number; it says how far beyond the fourth the moments must be finite.

## Remarks

The covariance of the inputs is the identity, which is what *isotropic* means. The entries need not be Gaussian.
