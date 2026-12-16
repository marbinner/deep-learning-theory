---
type: assumption
summary: The per-observation losses of the measure-valued objective each have a first variation whose gradient is bounded uniformly over distributions and observations, and, for the improved rates, a Hessian and a mixed second variation bounded too.
axis: objective
source: "[[suzuki2023convergence]]"
locator: "Section 4.2, Assumption 5"
review: draft
---

Let $G$ be a measure-valued objective on probability distributions on $\mathbb{R}^D$, its loss term given as an expectation $U_{\mathrm{loss}}(\rho)=\mathbb{E}_{Z\sim P}[\ell_{\mathrm{po}}(\rho,Z)]$ over observations $Z$ with law $P$, and let $V[\ell_{\mathrm{po}}]$ be the first variation of the per-observation loss $\ell_{\mathrm{po}}$ at a distribution, a function of the particle parameter. The condition holds if there is a constant $R_{\mathrm{po}}>0$ such that, for every distribution $\rho$ and every observation $Z$, the gradient of the per-observation first variation is bounded,

$$\sup_{\theta\in\mathbb{R}^D}\bigl\lVert\nabla V[\ell_{\mathrm{po}}](\rho)(\theta)\bigr\rVert\le R_{\mathrm{po}},$$

and, for the improved rates, its Hessian in the parameter and its mixed second variation in the parameter and the distribution are bounded by the same constant,

$$\sup_{\theta}\bigl\lVert\nabla_\theta\nabla_\theta^\top V[\ell_{\mathrm{po}}](\rho)(\theta)\bigr\rVert_{\mathrm{op}}\le R_{\mathrm{po}},\qquad \sup_{\theta,\theta'}\bigl\lVert\nabla_\theta\nabla_{\theta'}^\top\nabla^2_{\rho}V[\ell_{\mathrm{po}}](\rho)(\theta,\theta')\bigr\rVert_{\mathrm{op}}\le R_{\mathrm{po}}.$$

The first bound controls the variance of the mini-batch estimator of the first variation, $\sigma_{\mathrm{v},k}^2\le R_{\mathrm{po}}^2/B$; the second bounds the curvature of the per-observation first variation and its variation with the distribution, which is what the smoothness of the stochastic gradient of [[Smooth stochastic gradient of the first variation]] needs.

```quote
#### Assumption 5 .

- (i)

$\sup_{x\in\mathbb{R}^{d}}\|\nabla\frac{\delta\ell(\mu,z)}{\delta\mu}(x)\|\leq R$ for all $\mu\in{\mathcal{P}}$ and $z\in{\mathcal{Z}}$.

- (ii)

$\sup_{x}\|\nabla_{x}\nabla_{x}^{\top}\frac{\delta\ell(\mu,z)}{\delta\mu}(x)\|_{\mathrm{op}},~\sup_{x,x^{\prime}}\|\nabla_{x}\nabla_{x^{\prime}}^{\top}\frac{\delta^{2}\ell(\mu,z)}{\delta^{2}\mu}(x,x^{\prime})\|_{\mathrm{op}}\leq R$.

Note that point $(i)$ is required to bound the variance $\sigma^{2}_{v,k}$ (i.e., $\sigma^{2}_{v,k}\leq R^{2}/B$), whereas point $(ii)$ corresponds to the additional Assumption 4 required for the improved convergence rate.
```

> [!notation]
> - $G$ — the measure-valued objective.
> - $D$ — the dimension of the parameter space of one particle.
> - $\rho$ — a probability distribution on the parameter space.
> - $U_{\mathrm{loss}}$ — the loss term of the measure-valued objective, an expectation of the per-observation loss; the source writes it `U`.
> - $\ell_{\mathrm{po}}$ — the per-observation loss: a function of a distribution and one observation; the source writes it `\ell`, which the wiki reserves for the loss of one example as a function of the prediction, so the subscript marks it as per-observation.
> - $V[\ell_{\mathrm{po}}]$ — the first variation of the per-observation loss at a distribution, as a function of the particle parameter; the source writes its gradient `\nabla\frac{\delta\ell}{\delta\mu}`.
> - $Z$ — a random observation of the loss; the source writes it `z`.
> - $P$ — the law of the observations; the source writes it `P_Z`.
> - $\mathcal{Z}$ — the space of the observations; the source writes it with the same letter.
> - $R_{\mathrm{po}}$ — the uniform bound on the gradient of the per-observation first variation, and in part (ii) on its curvature; the source writes it `R`, which the wiki reserves for the risk, and the subscript marks it as per-observation.
> - $\sigma_{\mathrm{v}}$ — the standard deviation of the stochastic gradient, bounded by $R_{\mathrm{po}}/\sqrt B$ by part (i); the iteration enters as a second, italic subscript, as the source writes `\sigma_{v,k}`.
> - $\mathrm{op}$ — the operator norm of a matrix, written as a subscript on the norm.

## Remarks

- The source states this as Assumption 5, the condition of its mini-batch stochastic-gradient version; the variance-reduced version of [[suzuki2023convergence]] states the same two bounds per observation in part (i) of its Assumption 6, with the joint Lipschitz continuity of [[Bounded Lipschitz per-observation first variation]] added, and uses part (ii) only for the improved rate. The source notes after the assumption that part (i) is required to bound the variance $\sigma_{\mathrm{v},k}^2\le R_{\mathrm{po}}^2/B$ of the mini-batch estimator and that part (ii) corresponds to the additional smoothness Assumption 4 required for the improved convergence rate.
- The source writes the loss as `\ell`, the observation as `z`, the distribution as `\mu` and the parameter as `x`; this note writes $V[\ell_{\mathrm{po}}]$, $Z$, $\rho$ and $\theta$. The boundedness of the per-observation gradient is what makes the mini-batch estimator of [[Stochastic gradient of the first variation]] have variance at most $R_{\mathrm{po}}^2/B$.
- For the mean-field neural network example of the source, the condition holds when the neuron and its gradient are bounded (e.g., tanh activation) and the first derivative of the loss is Lipschitz with bounded second derivative (e.g., squared or logistic loss), as its Appendix A verifies.