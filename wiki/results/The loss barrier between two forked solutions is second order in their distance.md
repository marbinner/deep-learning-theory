---
type: result
summary: For two final child networks forked from a common point, the loss barrier curve along the segment is, to second order, the quadratic form of a convex combination of the two Hessians, plus terms cubic in the parameter difference.
rigor: proved
kind: proposition
provenance: published
source: "[[singh2024landscaping]]"
locator: "Proposition 1"
about: ["[[Linear mode connectivity]]"]
assumes: ["[[Forked training runs to convergence]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $\mathcal{L}$ be the training loss and let $\theta^\star_1, \theta^\star_2 \in \mathbb{R}^p$ satisfy [[Forked training runs to convergence]]. The [[Error barrier|loss barrier curve]] of the linear interpolation,

$$\bar{\mathcal{L}}(\alpha) = \mathcal{L}\bigl((1-\alpha)\theta^\star_1 + \alpha\theta^\star_2\bigr) - \bigl[(1-\alpha)\mathcal{L}(\theta^\star_1) + \alpha\mathcal{L}(\theta^\star_2)\bigr],$$

is, to second order in $\Delta\theta = \theta^\star_2 - \theta^\star_1$,

$$\bar{\mathcal{L}}(\alpha) = \frac{\alpha(1-\alpha)}{2}\, \Delta\theta^{\top} \bigl(\alpha \nabla_\theta^2 \mathcal{L}(\theta^\star_1) + (1-\alpha)\, \nabla_\theta^2 \mathcal{L}(\theta^\star_2)\bigr) \Delta\theta + O(\lVert \Delta\theta \rVert^3).$$

```quote
The loss barrier curve when linearly interpolating the final child networks ${{\boldsymbol{\theta}}^{\ast}_{1}}$ and ${{\boldsymbol{\theta}}^{\ast}_{2}}$ with weights $1-\alpha$ and $\alpha$ respectively, is given by [...] ${\mathcal{B}({\alpha;{{\boldsymbol{\theta}}^{\ast}_{1}},{{\boldsymbol{\theta}}^{\ast}_{2}}}})=\frac{\alpha(1-\alpha)}{2}({{\boldsymbol{\theta}}^{\ast}_{2}}-{{\boldsymbol{\theta}}^{\ast}_{1}})^{\top}\,\big(\alpha\nabla_{\boldsymbol{\theta}}^{2}{\mathcal{L}}({{\boldsymbol{\theta}}^{\ast}_{1}})+(1-\alpha)\nabla_{\boldsymbol{\theta}}^{2}{\mathcal{L}}({{\boldsymbol{\theta}}^{\ast}_{2}})\big)\,({{\boldsymbol{\theta}}^{\ast}_{2}}-{{\boldsymbol{\theta}}^{\ast}_{1}})+\mathcal{O}(\|{{\boldsymbol{\theta}}^{\ast}_{2}}-{{\boldsymbol{\theta}}^{\ast}_{1}}\|^{3})$
```

> [!notation]
> - $\bar{\mathcal{L}}(\alpha)$ — the loss barrier curve: the loss at the interpolated point above the linear interpolation of the two endpoint losses.
> - $\Delta\theta$ — the difference $\theta^\star_2 - \theta^\star_1$ between the two final child networks.

## Proof

The source proves it in Appendix A.1: expand the loss around each endpoint to second order, drop the first-order terms because both endpoints are stationary, multiply the two expansions by $1-\alpha$ and $\alpha$ and add, and rearrange.

## Remarks

- The proposition is an expansion with an explicit remainder, not a bound: it says what the barrier curve is to second order, and the error is cubic in the distance between the two networks.
- Because the endpoints are minima, the two Hessians are positive semi-definite, so the predicted barrier is non-negative unless the higher-order terms dominate; the barrier grows with the distance between the networks, measured through the geometry of the convex combination of the two Hessians.
- If the dominant eigenvectors of the two Hessians are aligned, the barrier is approximated by $\frac{\alpha(1-\alpha)}{2} \Delta\theta^{\top} \nabla_\theta^2 \mathcal{L}(\theta^\star_1) \Delta\theta$, which is maximized at $\alpha = 1/2$, as is often seen in practice.
- The source compares the predicted barrier with the measured one for ResNet-20 on CIFAR-10 forked at different epochs and finds the predictions in the right ballpark (Section 3 of the source). This is a check on one architecture, not a proof that the approximation holds in general.
- The source writes the parameters as `$\boldsymbol{\theta}^{*}_{1}$` and `$\boldsymbol{\theta}^{*}_{2}$`, the barrier curve as `$\mathcal{B}({\alpha;{\boldsymbol{\theta}}^{*}_{1},{\boldsymbol{\theta}}^{*}_{2}})$`; they are $\theta^\star_1$, $\theta^\star_2$ and $\bar{\mathcal{L}}(\alpha)$ here.
