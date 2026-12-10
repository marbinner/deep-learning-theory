---
type: assumption
summary: The loss is a quadratic form with a symmetric positive definite matrix and the stochastic gradients are Gaussian around the true gradient with covariance proportional to that matrix squared.
axis: objective
source: "[[balles2017dissecting]]"
locator: "Section 2, Model Problem (sQP)"
review: draft
---

The loss is a quadratic form with a symmetric positive definite matrix $Q$ and its minimum at $x^\star$,

$$\mathcal{L}(\theta) = \frac{1}{2}(\theta - x^\star)^\top Q\, (\theta - x^\star) + \frac{\sigma_\star^2}{2}\operatorname{tr}(Q),$$

and the stochastic gradients at $\theta$ are Gaussian around the true gradient with covariance $\sigma_\star^2 Q Q$.

where $\sigma_\star$ is the noise level: the inputs come from a Gaussian centred at the minimizer with variance $\sigma_\star^2$, and each stochastic gradient is the gradient at a random such input. The source calls the problem a stochastic quadratic problem, sQP.

```quote
Consider the loss function $\ell(\theta;x)=0.5\,(\theta-x)^{T}Q(\theta-x)$ with a symmetric positive definite matrix $Q\in\mathbb{R}^{d\times d}$ and "data" coming from the distribution $x\sim\mathcal{N}(x^{\ast},\nu^{2}I)$ with $\nu\in\mathbb{R}_{+}$. [...] Stochastic gradients are given by $g(\theta)=Q(\theta-x)\sim\mathcal{N}(\nabla\mathcal{L}(\theta),\nu^{2}QQ)$.
```

> [!notation]
> - $Q$ — the symmetric positive definite matrix of the quadratic loss, its Hessian; the source writes it `$Q$`.
> - $\sigma_\star$ — the noise level of the stochastic gradients; the source writes it `$\nu$`, a letter this wiki gives to the running average of the entrywise square of the gradient.

## Remarks

- The condition is a model problem, not a property of any trained network: it fixes both the shape of the loss and the law of its stochastic gradients, which is why closed-form comparisons of update directions are possible on it.
- The covariance $\sigma_\star^2 Q Q$ is the covariance of the gradient of the quadratic at a Gaussian input; it ties the noise to the curvature, with the noise growing in the directions of large curvature.
- The source uses the problem to compare the sign and gradient directions locally, in [[On a stochastic quadratic problem the sign direction is expected to be beneficial when the problem is noisy, ill-conditioned and diagonally dominant]].