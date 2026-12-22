---
type: assumption
summary: "The input dimension is large, the exponent with which the input variances fall is fixed, and there is no sample size because training uses the population loss."
axis: regime
source: "[[braun2025fast]]"
locator: "Theorem 1"
review: draft
---

The input dimension $d$ is larger than a constant, while the exponent $a > 1$ of the input variances stays fixed ([[Gaussian covariates with a power-law covariance spectrum of unit trace]]). The accuracy $\varepsilon$ that a statement asks for is at least of the order $d^{-(a-1)/2}$. The number of samples does not appear, since the dynamics are those of the population loss.

```quote
For $d$ sufficiently large, let $\varepsilon\gtrsim d^{-(a-1)/2}$. Under mild conditions on initialization
```

> [!notation]
> - $a$ — the exponent with which the input variances fall.
> - $\varepsilon$ — the accuracy to which the overlaps of the weights with themselves and with the signal are asked to reach their limits.
