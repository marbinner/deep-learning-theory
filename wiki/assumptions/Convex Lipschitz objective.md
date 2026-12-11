---
type: assumption
summary: The training objective is convex and its subgradients are bounded in norm by a constant, so it is Lipschitz.
axis: objective
source: "[[defazio2023dadaptation]]"
locator: "Section 1"
review: draft
---

The training objective $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}$ is convex and $G$-Lipschitz: for all $\theta$ and $\theta'$,

$$\lvert \mathcal{L}(\theta) - \mathcal{L}(\theta') \rvert \le G \, \lVert \theta - \theta' \rVert ,$$

so every subgradient $g \in \partial \mathcal{L}(\theta)$ has $\lVert g \rVert \le G$. The objective has at least one minimizer.

```quote
We consider the problem of unconstrained convex minimization, $$\min_{x\in\mathbb{R}^{p}}f(x),$$ where $f$ has Lipschitz constant $G$ and a non-empty set of minimizers.
```

> [!notation]
> - $G$ — the Lipschitz constant of the objective: the bound on the norm of its subgradients.
> - $g$ — a subgradient of the objective at the current parameters.

## Remarks

- The condition is on the objective as a function of the parameters, not on the loss of one example. A convex loss on a linear model gives it; a non-convex network does not.
- The objective need not be differentiable: the source allows any subgradient $g \in \partial \mathcal{L}(\theta)$, which is why its results apply to the non-smooth losses of convex classification.
- Both [[D-Adaptation]] and [[Prodigy]] state their convergence theorems for this setting, and both state that their deep learning experiments fall outside it.
