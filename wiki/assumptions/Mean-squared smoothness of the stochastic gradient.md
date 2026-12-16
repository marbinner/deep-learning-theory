---
type: assumption
summary: The stochastic gradient at two parameter vectors differs in expected squared norm by at most a constant times the squared distance between the vectors.
axis: algorithm
source: "[[arjevani2023lower]]"
locator: "Section 1, Eq. (4)"
review: draft
---

The stochastic gradient $g(\theta, z)$ of the training objective, with $z$ the oracle's random draw, satisfies a **mean-squared smoothness** property: for some constant $\bar U > 0$ and all parameter vectors $\theta, \theta'$ in $\mathbb{R}^p$,

$$\mathbb{E}_z \lVert g(\theta, z) - g(\theta', z) \rVert^2 \le \bar U^2 \lVert \theta - \theta' \rVert^2 .$$

The expectation is over the same oracle random variable on both sides, which is stronger than continuity of the expected gradient alone.

```quote
The stochastic gradient $g$ satisfies a
mean-squared smoothness property

$$\En_{z}\left\|g(x,z)-g(y,z)\right\|^{2}\leq{}\bar{L}^{2}\cdot\left\|x-y\right\|^{2}\quad\forall{}x,y\in\mathbb{R}^{d}.$$

(4)
```

> [!notation]
> - $\bar U$ — the mean-squared smoothness constant of the stochastic gradient, the square root of the bound in the displayed inequality.
> - $g$ — the stochastic gradient as a function of the parameter vector and the oracle's random draw.
> - $z$ — the oracle's random draw at a query point.

## Remarks

- The source writes the stochastic gradient `g`, the oracle variable `z`, the parameters `x` and `y`, and the constant `\bar{L}`; the wiki writes $g$, $z$, $\theta$, $\theta'$ and $\bar U$.
- The condition is in addition to bounded variance, [[Bounded variance of the stochastic gradient]], and is a property of the gradient estimator, hence of the algorithm rather than of the objective alone. By Jensen's inequality any objective with an $\bar U$-mean-squared smooth oracle is itself $\bar U$-smooth ([[arjevani2023lower]], Section 2).
- The lower bound under this condition is [[Randomized stochastic first-order methods need at least epsilon to the minus three queries under mean-squared smoothness]].
