---
type: definition
kind: quantity
summary: The length of the curve of normalized tangent vectors of a smooth curve in output space, which measures how much the curve bends.
aliases: [Length under the Gauss map]
source: "[[lucas2021analyzing]]"
locator: "Definition 2, Section 3.3"
review: draft
---

Let $z : (0,1) \to \mathbb{R}^{c}$ be a smooth curve, and let

$$\hat v(\alpha) = \frac{\partial_\alpha z(\alpha)}{\lVert \partial_\alpha z(\alpha) \rVert_2}$$

be its normalized tangent vector at $\alpha \in (0,1)$. The **Gauss length** of $z$ is the length of the curve of normalized tangents in projective space:

$$\int_0^1 \sqrt{\langle \partial_\alpha \hat v(\alpha), \partial_\alpha \hat v(\alpha) \rangle} \, \mathrm{d}\alpha .$$

```quote
Given a curve $\mathbf{z}:(0,1)\rightarrow\mathbb{R}^{d}$. Let $\hat{\mathbf{v}}(\alpha)=\frac{\partial\mathbf{z}}{\partial\alpha}/\|\frac{\partial\mathbf{z}}{\partial\alpha}\|_{2}$ denote the normalized tangent vectors. The length under the Gauss map (Gauss length) is given by:

$$\int_{0}^{1}\sqrt{\langle\partial_{\alpha}\hat{\mathbf{v}}(\alpha),\partial_{\alpha}\hat{\mathbf{v}}(\alpha)\rangle}d\alpha,$$

where $\partial_{\alpha}\hat{\mathbf{v}}(\alpha)$ denotes the pushforward of the Gauss map acting on the acceleration vector.
```

> [!notation]
> - $z(\alpha)$ — the curve in output space; the source writes it `\mathbf{z}` and uses the input dimension for its output dimension.
> - $c$ — the dimension of the output space.
> - $\hat v(\alpha)$ — the normalized tangent vector of the curve at $\alpha$.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.

## Remarks

- In the paper the curve is the logit interpolation of a network along the parameter line, $z(\alpha) = f(x; \theta_\alpha)$, and the Gauss length is zero for a linear curve ([[lucas2021analyzing]], Section 3.3).
- The quantity is used in [[A small Gauss length gives a monotone loss along an output-space interpolation]].
