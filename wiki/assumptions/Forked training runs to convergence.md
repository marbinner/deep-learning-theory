---
type: assumption
summary: The endpoints are the final parameters of two training runs that forked from a common point and ran to convergence, so the gradient of the loss vanishes at both.
axis: trajectory
about: ["[[Linear mode connectivity]]"]
source: "[[singh2024landscaping]]"
locator: "Appendix A.1, Proposition 1 and its proof"
review: draft
---

Let $\mathcal{L}$ be the training loss. The two endpoints $\theta^\star_1, \theta^\star_2 \in \mathbb{R}^p$ are the final parameters of two training runs that started from a common point and ran to convergence, so that the gradient of the loss vanishes at both,

$$\nabla_\theta \mathcal{L}(\theta^\star_1) = 0, \qquad \nabla_\theta \mathcal{L}(\theta^\star_2) = 0 .$$

```quote
The loss barrier when linearly interpolating the final child networks ${{\boldsymbol{\theta}}^{\ast}_{1}}$ and ${{\boldsymbol{\theta}}^{\ast}_{2}}$, forked from a common point ${\boldsymbol{\theta}}_{0}$, with weights $1-\alpha$ and $\alpha$ respectively, is given by [...]

The last line follows from the fact that at the optimum, $\nabla_{\boldsymbol{\theta}}{\mathcal{L}}({{\boldsymbol{\theta}}^{\ast}_{1}})=\mathbf{0}$ and $\nabla_{\boldsymbol{\theta}}{\mathcal{L}}({{\boldsymbol{\theta}}^{\ast}_{2}})=\mathbf{0}$.
```

## Remarks

- The condition is about the run itself: it says what the endpoints are, not what the architecture, the data or the optimizer is. Training runs that fork from a common point and are trained to a stationary point, as in [[frankle2020linear]], meet it; the runs of [[altintas2023disentangling]] are trained for 200 epochs — the linear models of Table 1 to a train cross entropy of 0.2 to 0.3, the non-linear models to a loss near zero — and the paper says nothing of the convergence of either; a pair of networks at an intermediate step does not.
- [[singh2024landscaping]] assume it of the two final child networks of its Proposition 1, and observe from it that the Hessians are positive semi-definite by the second-order optimality condition.
- The source writes the common starting point as `$\boldsymbol{\theta}_{0}$` and the final parameters as `$\boldsymbol{\theta}^{*}_{1}$` and `$\boldsymbol{\theta}^{*}_{2}$` ([[singh2024landscaping]], Appendix A.1).
