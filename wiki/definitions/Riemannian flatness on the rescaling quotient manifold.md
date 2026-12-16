---
type: definition
kind: quantity
summary: The spectral norm of the Riemannian Hessian of the training loss on the quotient manifold of parameters under layerwise positive rescaling.
source: "[[rangamani2019scale]]"
locator: "Definition 3 and Proposition 2.3"
about: ["[[Flat minima]]"]
review: draft
---

For a network with positively homogeneous activations, let $\mathcal{M}$ be the quotient manifold of parameter vectors under layerwise positive rescaling, with the metric $g$ induced by the layer-normalized metric on the parameter space. The **Riemannian flatness on the rescaling quotient manifold** at a point $[\theta] \in \mathcal{M}$ is the spectral norm of the Riemannian Hessian of the training loss $\mathcal{L}$ at that point, taken with respect to $g$:

$$\lVert \operatorname{Hess}_{\mathcal{M}} \mathcal{L}([\theta]) \rVert_{2,g}.$$

> [!notation]
> - $\mathcal{M}$ — the quotient manifold of parameter classes under layerwise positive rescaling.
> - $g$ — the Riemannian metric on the quotient manifold induced by the layer-normalized metric.
> - $\operatorname{Hess}_{\mathcal{M}}$ — the Riemannian Hessian on the quotient manifold.

```quote
The spectral norm of the Riemannian Hessian of a function $f:\mathcal{M}\rightarrow\mathbb{R}$ is defined as

$$||\textrm{Hess}f(W)||_{2,g}=\underset{\xi_{W}\in\mathcal{T}_{W}\mathcal{M},||\xi_{W}||_{g}=1}{\textrm{max}}g(\xi_{W},\textrm{Hess}f(W)[\xi_{W}])$$
```

## Remarks

- The source constructs the quotient from the equivalence relation in which the parameters of each layer are multiplied by a positive factor, the product of the factors is one, and proves that the layer-normalized metric is constant on each class (Proposition 2.3).
- The quantity is invariant to the rescaling symmetry by construction; the source uses it as its measure of sharpness in place of the spectral norm of the Euclidean Hessian.
- The source also extends the construction to networks with bias terms (Section 2.1, Proposition 2.5).
