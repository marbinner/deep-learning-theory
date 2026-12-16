---
type: assumption
summary: The loss is continuous and convex in the parameters for every example, the ambiguity set consists of distributions on the data space, and the model class and ambiguity set are convex and compact.
axis: [architecture, objective]
source: "[[sagawa2020distributionally]]"
locator: "Section 4, Proposition 1"
review: draft
---

The loss $\ell(\theta;(x,y))$ is continuous and convex in the model parameters $\theta$ for every $(x,y)$ in the data space $\mathcal{X}\times\mathcal{Y}$. The model class $\mathcal{M}$ and the ambiguity set $\mathcal{Q}$ are convex and compact, and every distribution in $\mathcal{Q}$ is supported on $\mathcal{X}\times\mathcal{Y}$.

```quote
Suppose that the loss $\ell(\cdot;z)$ is continuous and convex for all $z$ in $\mathcal{Z}$,
and let the uncertainty set $\mathcal{Q}$ be a set of distributions supported on $\mathcal{Z}$.
Assume that $\mathcal{Q}$ and the model family $\Theta\subseteq\mathbb{R}^{d}$ are convex and compact,
```

> [!notation]
> - $\mathcal{M}$ — the set of allowed models (parameter vectors $\theta$).
> - $\mathcal{Q}$ — the ambiguity set: the family of distributions under which the worst-case risk is taken.

## Remarks

- The source writes the example as `z` in a space `\mathcal{Z}` and the model family as `\Theta \subseteq \mathbb{R}^d`; this note writes $(x,y)\in\mathcal{X}\times\mathcal{Y}$ and $\mathcal{M}$, because $\Theta$ is the neural tangent kernel throughout the wiki.
- The condition is joint on the architecture (the model class is convex and compact) and the objective (the loss is continuous and convex in the parameters and the ambiguity set is convex and compact). It is the condition under which [[Convex group DRO is equivalent to importance weighting]] holds.
- The condition does not assume that the model class is a neural network or that the loss is convex in the prediction; it is stated directly in the parameters.
