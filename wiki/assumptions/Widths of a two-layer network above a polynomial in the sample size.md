---
type: assumption
summary: The width of the two-layer network is at least an explicit polynomial in the sample size over the smallest eigenvalue of the Gram matrix, so the network relates to a linear model with high probability.
axis: regime
source: "[[heckel2020early]]"
locator: "Theorem 2"
review: draft
---

A [[Two-layer ReLU network (definition)|two-layer ReLU network]] trained by early stopped [[Gradient descent (definition)|gradient descent]] is wide enough, its width $m$ satisfying

$$m \ge \Omega\Bigl(\frac{n^{10}}{\alpha^{15} \min(\nu, \omega)}\Bigr),$$

where $n$ is the sample size, $\alpha$ the smallest eigenvalue of the Gram matrix of the training inputs, and $\nu, \omega$ the scales of the initialization of the two layers. Under this bound the network is overparameterized enough for its gradient descent dynamics to be related to those of an associated linear model.

```quote
Let $\alpha>0$ be the smallest eigenvalue of the Gram matrix $\bm{\Sigma}$, suppose that the network is sufficiently wide, i.e.,
$k\geq\Omega\left(\frac{n^{10}}{\alpha^{15}\min(\nu,\omega)}\right)$, and suppose the initialization scale parameters obey $\nu\omega\leq\alpha/\sqrt{32\log(2n/\delta)}$ and $\nu+\omega\leq 1$ for some $\delta\in(0,1)$.
```

The source writes the width as `k`; this note calls it $m$, the width of the [[Two-layer ReLU network (definition)|two-layer ReLU network]] in this wiki's notation.

> [!notation]
> - $\alpha$ — the smallest eigenvalue of the Gram matrix of the training inputs.
> - $\nu$ — the scale of the second-layer weights at initialization.
> - $\omega$ — the scale of the first-layer weights at initialization.

## Remarks

- This is the overparameterization condition of Theorem 2; it sits with the initialization scales of [[Initialization scales of a two-layer network bounded by the Gram matrix]], which the same theorem also asks for.
- The source remarks that the exponents of $n$ and $\alpha$ in the bound can be improved (Section 3).
