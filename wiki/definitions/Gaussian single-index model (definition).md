---
type: definition
kind: object
summary: "A distribution on inputs and labels in which the label depends on the input only through its projection onto an unknown unit direction, with Gaussian inputs."
axis: [data, target]
source: "[[damian2024computational]]"
locator: "Definition 1.1"
review: draft
---

A **Gaussian single-index model** is a distribution of an input $x \in \mathbb{R}^d$ and a label $y \in \mathbb{R}$ in which $x$ is drawn from the standard Gaussian $\mathcal{N}(0, I_d)$ and the law of the pair $(z, y)$, with $z = w^\star \cdot x$, is a distribution $\mathcal{P}$ on $\mathbb{R}^2$ whose first marginal is the standard Gaussian $\mathcal{N}(0,1)$, with $\mathbb{E}[y^2] < \infty$, and which is not the product of its two marginals. The unit vector $w^\star \in \mathbb{S}^{d-1}$ is the unknown direction of the model, and the label depends on the input only through the projection $z$.

```quote
We say that a joint distribution $\mathbb{P}\in\mathcal{P}(\mathbb{R}^{d}\times\mathbb{R})$ follows a Gaussian single index model if there exists a probability measure $\mathsf{P}\in\mathcal{G}\subset\mathcal{P}(\mathbb{R}^{2})$ and $w^{\star}\in{S}^{d-1}$ such that $\mathbb{P}=[R_{w^{\star}}\otimes\mathrm{Id}]_{\#}[\gamma_{d-1}\otimes\mathsf{P}]$, where $R_{w^{\star}}\in\mathcal{O}_{d}$ is any orthogonal matrix whose last column is $w^{\star}$ [...] is the class of non-separable bivariate probability measures, whose first marginal is the standard one-dimensional Gaussian, and whose second-order moment w.r.t. its second argument is finite.
```

> [!notation]
> - $w^\star$ — the unknown unit direction of a single-index model, in $\mathbb{S}^{d-1}$.
> - $z$ — the projection $z = w^\star \cdot x$ of an input onto that direction.
> - $\mathcal{P}$ — the joint law of the projection and the label.

## Remarks

- The source writes the law of $(z, y)$ as `P` and the input Gaussian as `γ_d`; this note writes $\mathcal{P}$ and $\mathcal{N}(0, I_d)$.
- The source requires $\mathcal{P}$ not to be a product measure: if it were, the label would be independent of the direction and the direction could not be recovered.
- The source calls the case in which $y = \sigma(z)$ for a function $\sigma$ a **deterministic** single-index model, and calls $\sigma$ the link function; additive label noise is one of the non-deterministic cases it allows (Section 1.1).
