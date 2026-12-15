---
type: assumption
summary: "The covariance of the two latent features is scaled by a parameter s that is taken small: an asymptotic approximation the sensitivity analysis of the ReLU kernel uses to compute its integrals."
axis: regime
source: "[[hermann2024foundations]]"
locator: "Section 6"
review: draft
---

The covariance matrix of the latent features is written $\varsigma \begin{bmatrix} 1 & \mathrm{c}_{12} \\ \mathrm{c}_{12} & 1 \end{bmatrix}$ with a scale parameter $\varsigma > 0$ that the analysis takes to be small, and the integrals of the sensitivity analysis are computed in this asymptotic limit. The source checks numerically that the approximations do not change the trend of the theory's predictions when the actual ReLU kernel and a real, non-small covariance are used in simulation (Appendix I).

```quote
In addition, to be able to compute integrations that arise in the analysis, we resort to an asymptotic approximation which assumes covariance matrix is small. Specifically, we represent the covariance matrix as [...] where the scale parameter $s>0$ is considered to be small.
```

> [!notation]
> - $\varsigma$ — the scale of the covariance matrix of the latent features: the analysis takes $\varsigma$ small. The source writes it `s`; this wiki writes it with the Greek letter sigma because the experiments of the source use `s` as the subscript of the shortcut feature.
> - $\mathrm{c}_{12}$ — the correlation between the two latent features in the theory's indexing. The source writes it `\sigma_{12}`; this wiki writes it upright because $\sigma$ is a standard deviation throughout the wiki.

## Remarks

- The source's Section 6 introduces the approximation alongside two others: the focus on two-layer fully connected architectures, whose ReLU kernel has a closed form, and a quadratic approximation of the ReLU kernel function — written `h(u)` by the source, a one-argument function — by a quadratic polynomial with the coefficients $\frac{815}{3072}$ on its leading term. The quadratic approximation is part of the statement notes that use this condition, not of the condition itself.
- Appendix I of the source simulates the closed-form prediction of the theory with the actual ReLU kernel and a real covariance from finite training data, and finds the same trend, which is evidence that the small-covariance limit does not change the trend of the conclusion but is not a proof about finite covariances.