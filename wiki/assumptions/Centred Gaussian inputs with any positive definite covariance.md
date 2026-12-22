---
type: assumption
summary: The inputs are independent draws from a centred Gaussian distribution whose covariance is any positive definite matrix, so that the directions of the input space can have different variances.
axis: data
source: "[[karkada2026predicting]]"
locator: "Theorem 2"
review: draft
---

The inputs are independent draws $x \sim \mathcal{N}(0, \Sigma)$, where $\Sigma$ is positive definite and otherwise free. The variances along the principal directions may differ.

```quote
Let $\mu=\mathcal{N}(0,{\bm{\Sigma}})$ be a multivariate Gaussian measure with variance ${\bm{\Sigma}}\succ\mathbf{0}$ [...] be a dot-product kernel with coefficients
```

## Remarks

- [[Isotropic Gaussian covariates]] is the case $\Sigma = I_d$, and [[Gaussian inputs with an isotropic covariance]] the case of any multiple of it.
- [[Gaussian covariates with a power-law covariance spectrum of unit trace]] is the case in which the variances fall as a power of the rank of the direction.
