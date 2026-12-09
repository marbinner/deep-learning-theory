---
type: result
aliases: [The limiting norm of minimum-norm least squares decreases beyond the threshold]
summary: In the proportional limit on isotropic features, the squared norm of the minimum-norm least squares estimator rises to a divergence at the interpolation threshold and falls again as parameters are added.
rigor: proved
kind: corollary
provenance: published
source: "[[hastie2022surprises]]"
locator: "Corollary 1"
assumes: ["[[Linear model with additive noise]]", "[[Isotropic features with independent entries]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
models: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Assume the [[linear model with additive noise]] with signal strength $\lVert \beta \rVert^2 = r^2$, [[isotropic features with independent entries]], and [[proportional asymptotics]] with $p/n \to \gamma$, so that the noise has variance $\sigma^2$. Then the conditional expectation of the squared norm of the [[minimum-norm least squares estimator]] $\hat\beta$, given the training inputs $X$, converges almost surely:

$$\mathbb{E}\left[\lVert \hat\beta \rVert^2 \mid X\right] \to \begin{cases} r^2 + \sigma^2 \dfrac{\gamma}{1-\gamma} & \text{for } \gamma < 1, \\[2ex] \dfrac{r^2}{\gamma} + \sigma^2 \dfrac{1}{\gamma - 1} & \text{for } \gamma > 1. \end{cases}$$

For $\gamma > 1$ both terms fall as $\gamma$ grows.

> [!notation]
> - $r$ — the signal strength: the norm $\lVert \beta \rVert$ of the coefficient vector.

```quote
Corollary 1. Assume the conditions of Theorem 1. Then as $n,p\to\infty$, such that $p/n\to\gamma$, the squared $\ell_{2}$ norm of the min-norm least squares estimator (4) satisfies, almost surely, [...]

[...] We can see that the limiting norm, as a function of $\gamma$, has a somewhat similar profile to the limiting risk in (8): it is monotonically increasing on $(0,1)$, diverges at the interpolation boundary, and is monotonically decreasing on $(1,\infty)$.
```

## Proof

In the source, Section 3.3, which the authors say is calculated much as their Theorem 1 and which they state without proof.

## Remarks

- The display of Corollary 1 of [[hastie2022surprises]] is written as an expectation conditional on $X$ and labelled with almost sure convergence; the statement above keeps both of those as the source has them.
- The source writes the signal strength as $r^2$ for $\lVert\beta\rVert^2$ and the estimator's norm as `\|\hat{\beta}\|_{2}^{2}`, as here.
- The two terms of the second branch say what falls beyond the threshold: the signal that the estimate recovers, $\lVert\beta\rVert^2/\gamma$, and the noise that it absorbs, $\sigma^2/(\gamma-1)$.