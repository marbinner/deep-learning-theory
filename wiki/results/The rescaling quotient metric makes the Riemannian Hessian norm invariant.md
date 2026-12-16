---
type: result
summary: On the quotient manifold of parameters under layerwise positive rescaling, the layer-normalized Riemannian metric is constant on each equivalence class, so the spectral norm of the Riemannian Hessian is invariant to rescaling.
rigor: proved
kind: theorem
provenance: published
source: "[[rangamani2019scale]]"
locator: "Proposition 2.3 and Definition 3"
assumes: ["[[Fully connected network with homogeneous activations]]"]
independent-of: [data, target, objective, initialization, algorithm, regime]
shows: ["[[Rescaling symmetry]]"]
quantity: ["[[Riemannian flatness on the rescaling quotient manifold]]"]
about: ["[[Flat minima]]"]
review: draft
---

For a [[Fully connected network with homogeneous activations]], layerwise positive rescalings with product one identify parameters that compute the same function. The metric

$$g_W(u,v) = \sum_{l=1}^{L} \frac{\langle u^{(l)}, v^{(l)}\rangle}{\lVert W^{(l)}\rVert_F^2}$$

on the parameter space is constant on each equivalence class and therefore induces a Riemannian metric on the quotient manifold $\mathcal{M}$. The spectral norm of the Riemannian Hessian of the loss with respect to this metric is consequently the same at every parameter vector in a class, so the [[Riemannian flatness on the rescaling quotient manifold]] is invariant to the rescaling symmetry.

> [!notation]
> - $\mathcal{M}$ — the quotient manifold of parameter classes under layerwise positive rescaling.
> - $g_W$ — the layer-normalized Riemannian metric at the parameter vector $W$.
> - $u, v$ — tangent vectors at $W$, with layer blocks $u^{(l)}$ and $v^{(l)}$.
> - $F$ — a subscript marking the Frobenius norm.

```quote
#### Proposition 2.3 .

Let $\eta_{W}$ and $\xi_{W}$ be two tangent vectors at a point $W\in\overline{\mathcal{M}}$. The Riemannian metric $\overline{g}:\mathcal{T}_{W}\overline{\mathcal{M}}\times\mathcal{T}_{W}\overline{\mathcal{M}}$ defined by:

$$\overline{g}_{W}(\eta_{W},\xi_{W})=\sum_{i=1}^{L}\frac{\left<\eta_{W_{i}},\xi_{W_{i}}\right>}{||\textrm{vec}(W_{i})||_{2}^{2}}$$

is invariant within an equivalence class, and hence induces a metric for $\mathcal{M}$, $g_{\pi(W)}=\overline{g}_{W}$. Here $\langle\cdot,\cdot\rangle$ is the Euclidean inner product and $\eta_{W_{i}},\;\xi_{W_{i}}$ are tangent vectors at a point $W_{i}\in\overline{\mathcal{M}}_{i}$.
```

## Proof

The source proves the invariance by substituting the rescaled tangent vectors into the metric: each numerator is multiplied by the square of the layer factor and each denominator by the same square, so the factors cancel (Proposition 2.3). The metric therefore descends to the quotient, and Definition 3 defines the flatness measure as the spectral norm of the Riemannian Hessian with respect to it.

## Remarks

- The source extends the quotient construction to networks with biases (Proposition 2.5) and gives a Riemannian power method for estimating the spectral norm from Hessian-vector products (Algorithm 1).
- The invariance is a property of the metric and the Hessian on the quotient; the result does not itself assert a relation between the quotient flatness and test error.
