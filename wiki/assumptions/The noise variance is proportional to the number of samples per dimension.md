---
type: assumption
summary: The variance of the label noise is proportional to the number of samples per input dimension, with a fixed ratio, so the noise-to-sample-size ratio stays finite as the sample size grows.
axis: data
source: "[[xue2024final]]"
locator: "Theorem 3.1"
review: draft
---

The label noise has variance

$$\sigma^2 = \frac{n}{d}\,\kappa ,$$

where $n$ is the sample size, $d$ the input dimension and $\kappa > 0$ a fixed ratio: the **noise-to-sample-size ratio**. With the sample size growing without bound relative to the input dimension, the absolute noise grows with it, and what the analysis holds fixed is the ratio $\kappa$, which is the quantity the shape of the variance turns on.

> [!notation]
> - $\kappa$ — the noise-to-sample-size ratio, the variance of the label noise over the number of samples per input dimension.

```quote
Our analysis is conducted under the high-dimensional asymptotic limit where $n$, $d$, and $p$ tend to infinity, while maintaining the ratios $\frac{n}{d}=\psi$, $\frac{p}{d}=\gamma$, and $\frac{\sigma^{2}}{(n/d)}=\kappa$ constant. To simplify the analysis further, we set $\psi=\infty$. [...] We note that the noise-to-sample size ratio $\kappa$ remains finite, despite the infinite value of $\psi$.
```

> [!notation]
> - $\psi$ — the limit of the ratio of samples to input dimension, which the source sets to infinity.

## Remarks

- The ratio is the condition the whole result turns on: the noise-dependent part of the variance scales with $\kappa$, and the paper's Table 1 shows that the final ascent is absent when both $n/d$ and the penalty are small.
- The source scales the noise this way so that the noise-dependent variance has a finite limit that scales with $\kappa$; that limit also depends on the width-to-input-dimension ratio $p/d$ and on the factor $\lambda_0$ of the penalty (Section 3.1, Theorem 3.1).
