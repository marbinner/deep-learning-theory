---
type: assumption
summary: "The signal strength tends to zero with sample load $\\omega=O(\\beta^{-2})$ and a fixed number of masks per sample, while the masking ratio stays fixed."
axis: regime
source: "[[medinamoreira2026hidden]]"
locator: "Appendix D.2.1, Eq. (D.52)"
review: draft
---

In the [[Heteroscedastic spiked covariance data|heteroscedastic spiked covariance model]], in the [[Proportional growth of the sample and the input dimension|proportional growth limit]] with sample load $\omega=n/d$, the signal strength $\beta$ tends to zero, the load satisfies $\omega=O(\beta^{-2})$ and $\omega\beta^{2}=O(1)$, and the number $k$ of masks per sample is held fixed.

```quote
The weak-signal limit makes the sample cost of mask reuse explicit. Starting from the high-dimensional equations, we take $$\lambda_{R}=0,\qquad\beta\downarrow 0,\qquad\alpha=O(\beta^{-2}),\qquad K=O(1),$$ (D.52) with $\alpha\beta^{2}=O(1)$ and $K$ held fixed while the weak-signal limit is taken. The dynamic-mask coefficient is obtained afterward through the sequential limit $K\to\infty$.
```

## Remarks

- The quoted limit also sets the ridge coefficient $\lambda_R=0$; that objective condition is recorded separately in the statements that use this regime.
- The dynamic-masking limit $k\to\infty$ is taken sequentially after the weak-signal limit, not at the same time.
