---
type: definition
kind: property
summary: "Feature i starves the gradient for feature j when the response to feature j at the training optimum falls as the squared strength of feature i rises."
source: "[[pezeshki2021gradient]]"
locator: "Definition 2"
review: draft
---

Let $z_j^\star$ be the model's response to feature $j$ at a training optimum $\theta^\star$, and let $s_i$ be the strength of feature $i$ (the singular value of the neural tangent random feature matrix along feature $i$). Feature $i$ **starves the gradient for feature $j$** if

$$\frac{\mathrm{d}z_j^\star}{\mathrm{d}(s_i^2)}<0.$$

```quote
Let $z_{j}^{*}$ denote the model’s response to feature $j$ at training optimum $\theta^{*}$ [...] Feature $i$ starves the gradient for feature $j$ if
${dz^{*}_{j}}/{d(s_{i}^{2})}<0$.
```

> [!notation]
> - $z_j^\star$ — the response of the model to feature $j$ at the training optimum.
> - $s_i$ — the strength of feature $i$, its singular value in the neural tangent random feature matrix.
> - $\theta^\star$ — the parameters at the training optimum.

## Remarks

The source defines features and responses through the singular value decomposition of the label-signed neural tangent random feature matrix: feature $j$ is the $j$-th right singular direction and its strength $s_j$ is the corresponding singular value (Definition 1). Gradient starvation is the statement that increasing the strength of one feature decreases the learned response to another, so that a stronger feature can crowd out a weaker one at the optimum.
