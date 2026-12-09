---
type: assumption
aliases: [Bias term in homogeneous coordinates]
summary: Every unit of the network has a bias, which enters as the weight of a constant coordinate appended to each input.
axis: architecture
source: "[[basri2019convergence]]"
locator: "Section 4"
review: draft
---

Every input $x$ on the unit sphere is replaced by $(x, 1)/\sqrt{2}$, which has one coordinate more and again has norm one, and the network is applied to that. The weight that a unit gives to the constant coordinate is its bias.

```quote
This can be overcome by extending the model to use homogeneous coordinates, which introduce bias. For a point $\mathbf{x}\in\mathbb{S}^{d}$ we denote $\bar{\mathbf{x}}=\frac{1}{\sqrt{2}}(\mathbf{x}^{T},1)^{T}\in\mathbb{R}^{d+2}$, and apply (1) to $\bar{\mathbf{x}}$. [...] We assume bias is initialized at 0, and construct the corresponding $\bar{H}^{\infty}$ matrix.
```

## Remarks

- The source starts the biases at zero and the other first-layer weights from a Gaussian distribution, as in [[Gaussian first layer with a fixed second layer of random signs]].
- What the bias changes: without it, a two-layer ReLU network on the sphere has no odd frequencies above one, as [[A bias-free two-layer ReLU network cannot represent odd frequencies above one]] states.
