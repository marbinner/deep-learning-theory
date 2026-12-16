---
type: assumption
summary: "The number of PCA directions grows as a fixed fraction gamma of the input dimension as the dimension grows to infinity."
axis: regime
source: "[[wortsman2026random]]"
locator: "Proposition 2"
review: draft
---

The number of PCA directions $q$ grows proportionally to the dimension $d$ as $d\to\infty$, with the fraction

$$\gamma = \frac{q}{d}$$

fixed. The source writes the number of directions as $p$.

```quote
Consider centered data with distribution satisfying the assumptions of Theorem 1, and covariance of the form in Equation 4.5, with a fixed parameter $\rho\in(0,1)$. Let $L(\mathrm{SSR})$ and $L(\mathrm{PCA}_{p})$ denote the population limit of the generalization error for self-supervised ridge regression and PCA with $p$ directions, respectively. Let $\gamma:=\frac{p}{d}$. Then, as $d$ grows to infinity and $\lambda\to 0^{+}$, we have
```

> [!notation]
> - $q$ — the number of PCA directions; the source writes `p`.
> - $\gamma$ — the fraction of the dimension used as the number of PCA directions, $\gamma = q/d$.
> - $\rho$ — the autoregressive correlation parameter.

## Remarks

- The source's Proposition 2 shows that on the autoregressive covariance PCA beats the masked predictor only once the fraction $\gamma$ exceeds a threshold that increases with the correlation $\rho$; thus the number of directions must be extensive in the dimension.
