---
type: assumption
summary: The matrix-valued diffusion coefficient of the approximating SDE is continuously differentiable, and its outer product has smallest eigenvalue bounded away from zero on the domain.
axis: algorithm
source: "[[hu2017diffusion]]"
locator: "Definition 3 and Theorem 2"
review: draft
---

On a bounded connected open set $D$ of parameters with smooth boundary, the diffusion coefficient $Q(\theta)$ is continuously differentiable and the matrix $Q(\theta)Q(\theta)^\top$ is uniformly positive definite: $Q(\theta)Q(\theta)^\top$ is positive definite at every $\theta\in D$ and

$$\inf_{\theta\in D}\lambda_{\min}\!\bigl(Q(\theta)Q(\theta)^\top\bigr) > 0 .$$

```quote
We say a matrix valued function $M(x):D\to\mathbb{R}^{d\times d}$ is uniformly positive definite if $M(x)$ is positive definite at every point $x\in D$, and [...] In words, the smallest eigenvalue of $M(x)$ is positive and is bounded away from $0$.
```

> [!notation]
> - $Q(\theta)$ — the matrix-valued diffusion coefficient of the approximating stochastic differential equation.
> - $D$ — a bounded connected open set of parameters with smooth boundary containing the local minimum.

## Remarks

- The source's Definition 3 states the condition for a general matrix-valued function `M(x)`; Theorem 2 applies it to the source's $S(x)S(x)^\top$, where $S$ is the square root of the gradient noise covariance; the statement above writes the coefficient as $Q(\theta)$ and the parameters as $\theta$.
- The condition is uniform over the domain $D$, not merely pointwise; it is what makes every direction noisy in the large-deviation analysis of [[hu2017diffusion]].
