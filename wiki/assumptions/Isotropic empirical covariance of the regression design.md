---
type: assumption
summary: The empirical covariance of the regression design is the identity, so every direction of the inputs carries the same scale.
axis: data
source: "[[amin2026schedule]]"
locator: "Setup, Theorem 3.4"
review: draft
---

The empirical covariance of the design matrix is the identity, $\Sigma = \frac{1}{n}A^\top A = I$: the columns of the design are normalized so that every direction of the input space carries the same scale. No distribution on the inputs is assumed; the condition is on the design itself, and the source states it for the exact two-dimensional reduction of the normalized linear regression of [[amin2026schedule]].

```quote
Let $A\in\mathbb{R}^{n\times d}$ with $\Sigma:=\tfrac{1}{n}A^{\top}A\succ 0$, spectral condition number $\kappa=M/m$, and realizable target $y=A\beta$ with $\beta^{\top}\Sigma\beta=1$. [...] If $\Sigma=I$ and the schedule is constant, the dynamics are equivalent to the closed system
```

> [!notation]
> - $A$ — the design matrix of the regression; $\Sigma = \frac{1}{n}A^\top A$ is its empirical covariance, the wiki's covariance of the inputs.

## Remarks

- The condition is a property of the design matrix, not of a distribution on the inputs: [[Gaussian inputs with an isotropic covariance]] assumes a Gaussian input distribution with an isotropic covariance, which is a stronger condition on the data than the identity empirical covariance of a fixed design.
- The source's Limitations name anisotropic covariance as the setting the proof does not reach, so the condition is what the result needs.