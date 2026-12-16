---
type: assumption
summary: The per-observation losses of the finite-sum measure-valued objective each have a first variation whose gradient is bounded and jointly Lipschitz in the distribution and the particle parameter, with constants independent of the observation.
axis: objective
source: "[[suzuki2023convergence]]"
locator: "Section 4.3, Assumption 6"
review: draft
---

Let the loss term $U_{\mathrm{loss}}$ of a measure-valued objective on probability distributions on $\mathbb{R}^D$ be a finite sum of per-observation losses, $U_{\mathrm{loss}}(\rho)=\frac{1}{n}\sum_{i=1}^n\ell_{\mathrm{po},i}(\rho)$, and let $V[\ell_{\mathrm{po}}]$ be the first variation of the loss $\ell_{\mathrm{po}}$ at a distribution, a function of the particle parameter. The condition holds if there are constants $\Lambda>0$ and $R_{\mathrm{po}}>0$, the same for every observation, such that for every index $i$, every pair of distributions $\rho,\rho'$ with finite second moment and every pair of particle parameters $\theta,\theta'\in\mathbb{R}^D$,

$$\bigl\lVert\nabla V[\ell_{\mathrm{po},i}](\rho)(\theta)-\nabla V[\ell_{\mathrm{po},i}](\rho')(\theta')\bigr\rVert\le \Lambda\bigl(W_2(\rho,\rho')+\lVert\theta-\theta'\bigr\rVert\bigr),$$

$$\sup_{\theta\in\mathbb{R}^D}\bigl\lVert\nabla V[\ell_{\mathrm{po},i}](\rho)(\theta)\bigr\rVert\le R_{\mathrm{po}}.$$

The first bound is joint Lipschitz continuity of the gradient of the per-observation first variation in the $2$-Wasserstein distance and the particle parameter; the second bounds the gradient of the per-observation first variation uniformly over distributions and observations.

```quote
#### Assumption 6 .

- (i)

For any $i\in[n]$, it holds that $\left\|\nabla\frac{\delta\ell_{i}(\mu)}{\delta\mu}(x)-\nabla\frac{\delta\ell_{i}(\mu^{\prime})}{\delta\mu}(x^{\prime})\right\|\leq L(W_{2}(\mu,\mu^{\prime})+\|x-x^{\prime}\|)$ for any $\mu,\mu^{\prime}\in{\mathcal{P}}_{2}$ and $x,x^{\prime}\in\mathbb{R}^{d}$, and
$\sup_{x\in\mathbb{R}^{d}}\|\nabla\frac{\delta\ell_{i}(\mu)}{\delta\mu}(x)\|\leq R$ for any $\mu\in{\mathcal{P}}$.

- (ii)

Additionally, we have $\sup_{x}\|\nabla_{x}\nabla_{x}^{\top}\frac{\delta\ell_{i}(\mu)}{\delta\mu}(x)\|_{\mathrm{op}},\sup_{x,x^{\prime}}\|\nabla_{x}\nabla_{x^{\prime}}^{\top}\frac{\delta^{2}\ell_{i}(\mu)}{\delta^{2}\mu}(x,x^{\prime})\|_{\mathrm{op}}\leq R$.

Here again, point (i) is required to bound $\sigma^{2}_{v,k}$ and point (ii) yields Assumption 4.
```

> [!notation]
> - $U_{\mathrm{loss}}$ — the loss term of the measure-valued objective, a finite sum of the per-observation losses; the source writes it `U`.
> - $D$ — the dimension of the parameter space of one particle.
> - $\ell_{\mathrm{po}}$ — the per-observation loss of observation $i$, a function of the distribution of the particles; the source writes it `\ell_i`, and the subscript marks the loss as per-observation because the wiki's `\ell_i` is the loss of one example as a function of the parameters.
> - $V[\ell_{\mathrm{po}}]$ — the first variation of the per-observation loss at a distribution, as a function of the particle parameter; the source writes its gradient `\nabla\frac{\delta\ell_i}{\delta\mu}`.
> - $\rho$ — a probability distribution on the parameter space; primes denote a second distribution.
> - $\Lambda$ — the joint Lipschitz constant of the gradient of the per-observation first variation, the same for every observation; the source writes it `L`, which the wiki reserves for the depth of a network.
> - $R_{\mathrm{po}}$ — the uniform bound on the gradient of the per-observation first variation, the same for every observation; the source writes it `R`, which the wiki reserves for the risk.
> - $W_2$ — the $2$-Wasserstein distance between distributions.

## Remarks

- The source states this as part (i) of Assumption 6, the condition of its variance-reduced version; part (ii) adds the bounded curvature of the per-observation first variation, which [[Bounded per-observation first variation of the measure-valued objective]] records for the stochastic-gradient version, and which the source uses only for the improved rate of [[SVRG mean-field Langevin dynamics beats the full-gradient method in total gradient complexity]]. The source notes that part (i) is required to bound the variance of the SVRG estimator and that part (ii) yields the smoothness Assumption 4.
- The source writes the losses as `\ell_i`, the distributions as `\mu` and the parameter as `x`; this note writes $V[\ell_{\mathrm{po},i}]$, $\rho$ and $\theta$. For the empirical risk of a mean-field neural network the condition holds when every per-example loss has a bounded, jointly Lipschitz gradient of its first variation, as Appendix A of the source verifies for bounded neurons and a loss with Lipschitz derivative.
- The condition is the per-observation counterpart of [[Bounded Lipschitz first variation with bounded second variation]]: it replaces the bound on the first variation of the whole loss term by the same bound on each observation, which is what a finite sum needs so that every term of the SVRG estimator is controlled.