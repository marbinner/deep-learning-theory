---
type: result
summary: The path that natural gradient descent follows, in the limit of infinitesimal steps, is the same under any smooth invertible reparameterization of the model.
rigor: proved
kind: theorem
provenance: published
source: "[[martens2020natural]]"
locator: "Theorem 1 and Corollary 2"
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $\theta = \zeta(\gamma)$ be a smooth invertible reparameterization of the model, with $\gamma$ the parameters in the new parameterization, let $\mathcal{L}$ be the training objective, and suppose that the two iterations start from corresponding parameters, $\theta_0 = \zeta(\gamma_0)$. Suppose either that $\zeta$ is affine or that the update per unit of step size is uniformly continuous in $\theta$ and uniformly bounded in norm, that there is a $C \ge 0$ with $\lVert Q_i(\gamma)\rVert_2 \le C$ for every $i$ and $\gamma$, and that $\eta \to 0$, as in Corollary 2 of the source. Then the iteration of [[Natural gradient descent]],

$$\theta_{t+1} = \theta_t - \eta\,F(\theta_t)^{-1}\nabla_\theta \mathcal{L}(\theta_t) ,$$

follows the same path in the space of models as the iteration in the new parameterization,

$$\gamma_{t+1} = \gamma_t - \eta\,F(\gamma_t)^{-1}\nabla_\gamma \mathcal{L}(\zeta(\gamma_t)) ,$$

in the limit $\eta \to 0$: the path of $\gamma_t$, mapped through $\zeta$, is the path of $\theta_t$. For a finite step size $\eta$, the two paths differ at each step by an error of order $\eta^2$, so the invariance is exact only in the limit.

```quote
#### Corollary 2 .

Suppose that $B_{\theta}$ and $B_{\gamma}$ are invertible matrices satisfying

$\displaystyle J_{\zeta}^{\top}B_{\theta}J_{\zeta}=B_{\gamma}$

for all values of $\theta$. Then the path followed by an iterative optimizer working in $\theta$-space and using additive updates of the form $d_{\theta}=-\alpha B_{\theta}^{-1}\nabla h$ is the same as the path followed by an iterative optimizer working in $\gamma$-space and using additive updates of the form $d_{\gamma}=-\alpha B_{\gamma}^{-1}\nabla_{\gamma}h$, provided that the optimizers use equivalent starting points (i.e. $\theta_{0}=\zeta(\gamma_{0})$), and that either

[...]

So from these results we see that natural gradient-based methods that take finite steps will not be invariant to smooth invertible reparameterizations $\zeta$, although they will be approximately invariant, and in a way that depends on the degree of curvature of $\zeta$ and the size $\alpha$ of the step-size.
```

> [!notation]
> - $\zeta$ — a smooth invertible reparameterization of the model, which maps the parameters $\gamma$ to the parameters $\theta$.
> - $\gamma$ — the parameters of the model in the new parameterization.
> - $J_f$ — the Jacobian of the network output with respect to the parameters.
> - $A$ — the inner matrix of a curvature matrix, of the size of the network output.
> - $Q_i$ — the Hessian of the $i$-th component of the reparameterization $\zeta$.
> - $C$ — a bound on the spectral norm of those Hessians.

## Proof

In the source, Theorem 1 and Corollary 2, with the proof of Corollary 2 in Appendix E. The source first shows that a curvature matrix of the form $\mathbb{E}[J_f^\top A J_f]$ satisfies the condition $J_\zeta^\top B_\theta J_\zeta = B_\gamma$, because the Jacobian of the reparameterized model is $J_f J_\zeta$; the Fisher is of this form with the inner matrix the Fisher of the predictive distribution, and the Hessian is not (Section 12.1). Corollary 2 then gives the invariance of the path in the limit of infinitesimal steps.

## Remarks

- The source writes the objective as `h`, the step size as `\alpha` and the reparameterization as `\zeta`, and it states the result for a general curvature matrix `B`. This note writes the objective as $\mathcal{L}$, the step size as $\eta$ and the curvature matrix as the Fisher $F$, which is the case the source applies it to.
- The statement is about the path, not about the loss: two parameterizations that follow the same path in the space of models can have different losses at the same step, because the loss is a function of the parameters. The source says that the invariance is only approximate for a finite step and that the error depends on the curvature of $\zeta$ and on the step size (Section 12).
- The source notes that the Hessian does not satisfy the condition, so the invariance is a property of the Fisher and of curvature matrices of the same form, not of second-order methods in general (Section 12.1).
