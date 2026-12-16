---
type: assumption
summary: The loss term of the measure-valued objective has a first variation whose gradient is bounded and Lipschitz jointly in the distribution and the particle parameter, and whose second variation is bounded by a quadratic.
axis: objective
source: "[[suzuki2023convergence]]"
locator: "Section 3, Assumption 2"
review: draft
---

Let $G$ be a measure-valued objective on probability distributions on $\mathbb{R}^D$, written as a loss term plus a regularizer, and let $V_{\mathrm{loss}}[\rho]$ be the first variation of its loss term at a distribution $\rho$, a function of the particle parameter. The condition holds if there are constants $\Lambda>0$, $c_\Lambda\ge0$ and $R_{\mathrm{bv}}>0$ such that, for every pair of distributions $\rho,\rho'$ with finite second moment and every pair of particle parameters $\theta,\theta'\in\mathbb{R}^D$, the gradient of the first variation of the loss term is jointly Lipschitz,

$$\bigl\lVert\nabla V_{\mathrm{loss}}[\rho](\theta)-\nabla V_{\mathrm{loss}}[\rho'](\theta')\bigr\rVert\le \Lambda\bigl(W_2(\rho,\rho')+\lVert\theta-\theta'\bigr\rVert\bigr),$$

its second variation is bounded by a quadratic,

$$\bigl|\nabla^2_{\theta\theta'}V_{\mathrm{loss}}[\rho](\theta,\theta')\bigr|\le \Lambda\bigl(1+c_\Lambda(\lVert\theta\rVert^2+\lVert\theta'\rVert^2)\bigr),$$

and the gradient of the first variation of the loss term is bounded uniformly over distributions and parameters,

$$\bigl\lVert\nabla V_{\mathrm{loss}}[\rho](\theta)\bigr\rVert\le R_{\mathrm{bv}}.$$

The first bound is joint Lipschitz continuity in the $2$-Wasserstein distance and the particle parameter; the second bounds the second variation of the loss term; the third bounds the gradient of the first variation itself by $R_{\mathrm{bv}}$.

```quote
#### Assumption 2 .

There exists $L>0$ such that
$\left\|\nabla\frac{\delta U(\mu)}{\delta\mu}(x)-\nabla\frac{\delta U(\mu^{\prime})}{\delta\mu}(x^{\prime})\right\|\leq L(W_{2}(\mu,\mu^{\prime})+\|x-x^{\prime}\|)$ and $\left|\frac{\delta^{2}U(\mu)}{\delta\mu^{2}}(x,x^{\prime})\right|\leq L(1+c_{L}(\|x\|^{2}+\|x^{\prime}\|^{2}))$
for any $\mu,\mu^{\prime}\in{\mathcal{P}}_{2}$ and $x,x^{\prime}\in\mathbb{R}^{d}$.
Also, there exists $R>0$ such that $\|\nabla\frac{\delta U(\mu)}{\delta\mu}(x)\|\leq R$ for any $\mu\in{\mathcal{P}}$ and $x\in\mathbb{R}^{d}$.
```

> [!notation]
> - $G$ — the measure-valued objective.
> - $D$ — the dimension of the parameter space of one particle.
> - $\rho$ — a probability distribution on the parameter space.
> - $V_{\mathrm{loss}}$ — the first variation of the loss term of $G$ at a distribution, as a function of the particle parameter; its gradient in the parameter is written $\nabla V_{\mathrm{loss}}$. The source writes it `\nabla\frac{\delta U}{\delta\mu}`.
> - $\Lambda$ — the joint Lipschitz constant of the gradient of the first variation of the loss term, in the $2$-Wasserstein distance and the particle parameter; the source writes it `L`, which the wiki reserves for the depth of a network.
> - $c_\Lambda$ — the constant of the quadratic growth of the bound on the second variation; the source writes it `c_L`.
> - $R_{\mathrm{bv}}$ — the uniform bound on the gradient of the first variation of the loss term; the source writes it `R`, which the wiki reserves for the risk, and the subscript marks the bound as that of this condition.
> - $W_2$ — the $2$-Wasserstein distance between distributions.

## Remarks

- The source states the three bounds together in Assumption 2, writing the loss term as `U`, the distributions as `\mu` and the parameter as `x`; this note keeps them together because they are one smoothness condition on the loss term of the measure-valued objective and the constants $\Lambda$ and $R_{\mathrm{bv}}$ enter the rates of [[suzuki2023convergence]] together. The joint Lipschitz bound is the same kind of bound as in [[Bounded Lipschitz gradient of the first variation]], which states it for the first variation of the whole free energy and adds smoothness of the gradient and joint continuity of its Hessian; what is new here is the bound on the second variation and the uniform bound $R_{\mathrm{bv}}$ on the gradient of the first variation, which the source needs for the discretization error of the uniform-in-time propagation of chaos and for the variance of the stochastic gradient.
- The source notes after Assumption 2 that the bound on the second variation is only required to derive the discretization error corresponding to the uniform-in-time propagation of chaos, and that under these assumptions the entropy-regularized objective has a unique minimizer which is absolutely continuous with respect to the Lebesgue measure and satisfies the self-consistent Gibbs condition.
- Appendix A of the source verifies the assumption for its three examples: a mean-field neural network with bounded neurons, bounded gradients and a loss with Lipschitz derivative and bounded second derivative (tanh activation, squared or logistic loss); MMD minimization with a smooth light-tailed kernel such as the Gaussian RBF kernel; and KSD minimization with a light-tailed kernel.