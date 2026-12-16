---
type: assumption
summary: The loss is convex and subdifferentiable in the parameters, as the online-to-batch conversion requires.
axis: objective
source: "[[orabona2019online]]"
locator: "Theorem 3.1"
review: draft
---

The loss is a convex function of the parameters $\theta$ and is subdifferentiable in $\theta$ on the feasible set: at every point it has at least one subgradient. The theorem of [[orabona2019online]] on online-to-batch conversion is stated under this condition.

```quote
Let $\mathcal{V}$ be a non-empty closed convex set of $\mathbb{R}^{d}$, $F(\boldsymbol{x})=\mathbb{E}[f(\boldsymbol{x},\boldsymbol{\xi})]$ where the expectation is w.r.t. $\boldsymbol{\xi}$ drawn from a distribution $\rho$ over some vector space $\mathcal{X}$, and $f:\mathcal{V}\times\mathcal{X}\rightarrow\mathbb{R}$ is convex and subdifferentiable in the first argument in $\mathcal{V}$.
```

## Remarks

- The source states the condition in Theorem 3.1 together with independent samples drawn from a distribution and a nonempty closed convex feasible set.
- The condition is the one the source needs for the online-to-batch conversion of [[Online-to-batch conversion bounds expected excess risk]]; it is weaker than differentiability, which the same source assumes only for the differentiable setting of projected online gradient descent.
