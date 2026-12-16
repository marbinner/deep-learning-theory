---
type: definition
kind: object
summary: A one-parameter convex potential on coefficient vectors whose scale interpolates between a weighted l1 norm at small scale and a weighted l2 norm at large scale.
source: "[[papazov2024leveraging]]"
locator: "Section 3.1, Eq. (6)"
about: ["[[Implicit bias of gradient descent]]"]
review: draft
---

For a vector $\delta \in \mathbb{R}_{>0}^d$, the **hyperbolic entropy** at scale $\delta$ is the function $\psi_\delta : \mathbb{R}^d \to \mathbb{R}$ defined coordinatewise on a coefficient vector $z \in \mathbb{R}^d$ by

$$\psi_\delta(z) = \frac{1}{4} \sum_{j=1}^{d} \left( 2 z_j \operatorname{arcsinh}\!\left(\frac{2 z_j}{\delta_j}\right) - \sqrt{4 z_j^2 + \delta_j^2} + \delta_j \right).$$

It is the potential of the Bregman divergence $D_{\psi_\delta}(z, z') = \psi_\delta(z) - \psi_\delta(z') - \langle \nabla \psi_\delta(z'), z - z' \rangle$ used to characterize the bias of gradient flow and momentum gradient flow on a diagonal linear network.

```quote
where for ${\Delta}\in{\mathbb{R}}_{>0}^{d}$, $\psi_{{\Delta}}:{\mathbb{R}}^{d}\to{\mathbb{R}}$ denotes the hyperbolic entropy function (Ghai et al., 2020) at scale ${\Delta}$:

$\psi_{\Delta}({\theta})=\frac{1}{4}\sum_{i=1}^{d}\left(2{\theta}_{i}\arcsinh\left(\frac{2{\theta}_{i}}{{\Delta}_{i}}\right)-\sqrt{4{\theta}_{i}^{2}+{\Delta}_{i}^{2}}+{\Delta}_{i}\right),$

(6)
```

> [!notation]
> - $\delta$ — the positive scale vector of the entropy, one coordinate per input coordinate; the source writes it `\Delta`.
> - $z$ — a vector of coefficients of the linear predictor.
> - $\psi_\delta$ — the hyperbolic entropy at scale $\delta$.
> - $D_{\psi_\delta}$ — its Bregman divergence.
> - $\operatorname{arcsinh}$ — the inverse hyperbolic sine.

## Remarks

- As the magnitude of $\delta$ goes from $0$ to $+\infty$, $\psi_\delta$ interpolates between a weighted $\ell_1$ norm and a weighted squared $\ell_2$ norm ([[papazov2024leveraging]], Section 3.1, citing Theorem 2 of the source it follows). In the diagonal linear network, the scale of the initialization or the asymptotic balancedness sets where on this interpolation the selected interpolator lies.
