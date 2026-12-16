---
type: assumption
summary: "The finite-dimensional predictive sufficient statistic has positive-definite covariance matrix."
axis: data
source: "[[hong2026predictive]]"
locator: "Theorem 5"
review: draft
---

Let $(U_\tau)_{\tau\in\mathbb{Z}}$ be a stationary process on a finite alphabet and let $T_\tau\in\mathbb{R}^k$ be a [[Predictive sufficient statistic|predictive sufficient statistic]] of its past. The condition is that the covariance matrix $\operatorname{Cov}(T_\tau)$ is positive definite.

```quote
Suppose $T_{t}\in\mathbb{R}^{k}$ is predictive sufficient and $\operatorname{Cov}(T_{t})$ is positive definite.
```

> [!notation]
> - $\mathbb{Z}$ — the integers, indexing the process in time.
> - $\tau$ — integer time index of the process.
> - $T_\tau$ — a predictive sufficient statistic of the past, in $\mathbb{R}^k$.

## Remarks

- Full rank of the covariance makes the linear least-squares transition of the statistic unique ([[hong2026predictive]], Theorem 5).
- Under this condition, the source states that the statistic determines the Bayes next-token posterior and is identified only up to an invertible linear transformation ([[hong2026predictive]], Theorem 5).
