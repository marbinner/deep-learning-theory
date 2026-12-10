---
type: assumption
summary: The local smoothness of the objective, the norm of its Hessian where it exists, is bounded by a constant plus a constant times the gradient norm raised to a power below two.
axis: objective
source: "[[li2023convergence]]"
locator: "Definition 3.2, Assumption 2"
review: draft
---

The objective $\mathcal{L}$ is **$(\rho, \Lambda_0, \Lambda_\rho)$-smooth** for constants $\rho, \Lambda_0, \Lambda_\rho \ge 0$ with $\rho < 2$: at almost every point of its domain,

$$\lVert \nabla_\theta^2 \mathcal{L}(\theta) \rVert \le \Lambda_0 + \Lambda_\rho \, \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^\rho ,$$

so the curvature is allowed to grow with the gradient norm, but only sub-quadratically. The condition contains the Lipschitz gradient condition of [[Lipschitz gradient of the training objective]] as its special case $\rho = 0$ — the source does not assume the Lipschitz condition, it assumes this condition and relaxes the Lipschitz one; with $\rho = 1$ it is the $(L_0, L_1)$ smoothness condition used in analyses of language models.

```quote
A differentiable real-valued function $f$ is $(\rho,L_{0},L_{\rho})$ smooth for some constants $\rho,L_{0},L_{\rho}\geq 0$ if the following inequality holds almost everywhere in $\dom(f)$

$\displaystyle\left\|\nabla^{2}f(x)\right\|\leq L_{0}+L_{\rho}\left\|\nabla f(x)\right\|^{\rho}.$
```

> [!notation]
> - $\rho$ — the power of the gradient norm in the bound on the local smoothness, below two.
> - $\Lambda_0$, $\Lambda_\rho$ — the two constants of the sub-quadratic smoothness bound.

## Remarks

- The source writes the objective `f`, the point `x` and the Hessian `\nabla^2 f(x)`; the wiki writes $\mathcal{L}$ and $\theta$, as in [[Lipschitz gradient of the training objective]]. The source's smoothness constants `L_0` and `L_\rho` are written $\Lambda_0$ and $\Lambda_\rho$ here, because the wiki reserves $L$ for the depth of a network.
- The condition is local in the gradient norm: far from critical points the curvature may be large, which is what makes it fit objectives whose Hessian grows, such as the ones encountered in training networks, better than a global Lipschitz gradient does.
- The bound on the Hessian norm holds almost everywhere, and the source proves that it implies a local Lipschitz condition on the gradient: within a neighbourhood whose radius shrinks as the gradient grows, the gradient does not change faster than the bound allows.
- [[Adam converges to a stationary point of a non-convex objective under relaxed assumptions]] is proved under this condition together with an objective that is differentiable, closed and bounded below.