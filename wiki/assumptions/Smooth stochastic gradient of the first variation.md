---
type: assumption
summary: The stochastic gradient of the first variation and the full first variation are differentiable in the particle parameters with bounded second-order remainders, and their Jacobians agree in mean square up to a vanishing factor.
axis: algorithm
source: "[[suzuki2023convergence]]"
locator: "Section 4.1, Assumption 4"
review: draft
---

Let $G$ be a measure-valued objective with first variation $V[\rho]$, let $\hat\rho_k$ be the empirical distribution of a system of $N$ particles with parameters $\theta^{(j)}$ at an iteration $k$ of a discretized mean-field Langevin dynamics, let $v_k$ be the stochastic gradient of the first variation at particle $i$ and let $\nabla V[\hat\rho_k](\theta^{(i)})$ be the full first variation at that particle. The condition holds if both are differentiable with respect to the particle parameters and, writing $P$ for either of them as a function of the particle parameters, there is a constant $Q>0$ such that

$$\bigl\lVert P(\theta')-P(\theta)-\textstyle\sum_{j=1}^{N}\nabla_{\theta^{(j)}}P(\theta)^\top(\theta^{\prime(j)}-\theta^{(j)})\bigr\rVert\le Q\,\frac{\sum_{j\ne i}\lVert\theta^{\prime(j)}-\theta^{(j)}\rVert^2+N\lVert\theta^{\prime(i)}-\theta^{(i)}\rVert^2}{2N},$$

the Jacobians of the two agree in mean square,

$$\mathbb{E}\bigl\lVert\nabla_{\theta^{(j)}}v_k^\top-\nabla_{\theta^{(j)}}\nabla V[\hat\rho_k](\theta^{(i)})^\top\bigr\rVert_{\mathrm{op}}^2\le\frac{1+\delta_{ij}N^2}{N^2}\,\tilde\sigma_{\mathrm{v},k}^2,$$

and the stochastic gradient is Lipschitz in the particle parameter and the empirical distribution,

$$\lVert v_k(\theta^{(i)})-v_k(\theta^{\prime(i)})\rVert\le \Lambda\bigl(W_2(\hat\rho_k,\hat\rho_k')+ \lVert\theta^{(i)}-\theta^{\prime(i)}\rVert\bigr),$$

for all pairs of particle configurations, where $\delta_{ij}$ is the indicator that $i=j$ and primes denote a second configuration of the particles.

```quote
#### Assumption 4 .

$v_{k}^{i}(\mathscr{X}_{0:k},\omega_{k}^{i})$ and $D_{m}^{i}F(\mathscr{X}_{k})=\nabla\frac{\delta F(\mu_{\mathscr{X}_{k}})}{\delta\mu}(X_{k}^{i})$ are differentiable w.r.t. $(X_{k}^{j})_{j=1}^{N}$
and, for either $G(\mathscr{X}_{k})=v_{k}^{i}(\mathscr{X}_{0:k},\omega_{k}^{i})$ or $G(\mathscr{X}_{k})=D_{m}^{i}F(\mathscr{X}_{k})$ as a function of $\mathscr{X}_{k}$, it is satisfied that
$\|G(\mathscr{X}^{\prime}_{k})-G(\mathscr{X}_{k})-\sum_{j=1}^{N}\nabla_{X_{k}^{j}}^{\top}G(\mathscr{X}_{k})\cdot(X^{\prime j}_{k}-X_{k}^{j})\|\leq Q\frac{\sum_{j\neq i}\|X^{\prime j}_{k}-X_{k}^{j}\|^{2}+N\|X^{\prime i}_{k}-X_{k}^{i}\|^{2}}{2N}$ for some $Q>0$ and $\mathscr{X}_{k}=(X_{k}^{j})_{j=1}^{N}$ and $\mathscr{X}^{\prime}_{k}=(X^{\prime j}_{k})_{j=1}^{N}$. We also assume
$\textstyle\mathbb{E}_{\omega_{k}}\big[\big\|\nabla_{X_{k}^{j}}v_{k}^{i}(\mathscr{X}_{0:k},\omega_{k}^{i})^{\top}-\nabla_{X_{k}^{j}}D_{m}^{i}F(\mathscr{X}_{k})^{\top}\big\|_{\mathrm{op}}^{2}\big]\leq\frac{1+\delta_{i,j}N^{2}}{N^{2}}\tilde{\sigma}_{v,k}^{2}$,
and $\|v_{k}^{i}((\mathscr{X}_{k},\mathscr{X}_{0:k-1}),\omega_{k}^{i})-v_{k}^{i}((\mathscr{X}^{\prime}_{k},\mathscr{X}_{0:k-1}),\omega_{k}^{i})\|\leq L(W_{2}(\mu_{\mathscr{X}_{k}},\mu_{\mathscr{X}^{\prime}_{k}})+\|X_{k}^{i}-X_{k}^{\prime i}\|)$.
```

> [!notation]
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution, a function of the particle parameter.
> - $\rho$ — a probability distribution on the parameter space.
> - $\hat\rho$ — the empirical distribution of the finite system of particles at an iteration; subscripts name the iteration.
> - $N$ — the number of particles of the finite system; the wiki's `m` is the width of a layer, so this note writes the source's `N`.
> - $v$ — the stochastic gradient of the first variation at one particle; its subscript names the iteration.
> - $P$ — the placeholder of the source's statement: either the stochastic gradient or the full first variation, as a function of the particle parameters; the source writes it `G`, which the wiki reserves for the objective.
> - $Q$ — the constant of the second-order remainder of the stochastic gradient and of the full first variation as functions of the particle parameters.
> - $\tilde\sigma_{\mathrm{v}}$ — the mean-square bound on the difference of the Jacobians of the stochastic gradient and of the full first variation; the iteration enters as a second, italic subscript, as the source writes `\tilde{\sigma}_{v,k}`.
> - $\delta_{ij}$ — the indicator that $i=j$, so that the bound on the Jacobians is looser by a factor $N^2$ for the particle $i$ itself than for the others.
> - $\Lambda$ — the Lipschitz constant of the stochastic gradient in the particle parameter and the empirical distribution; the source writes it `L`, which the wiki reserves for the depth of a network.
> - $W_2$ — the $2$-Wasserstein distance between distributions.
> - $\mathrm{op}$ — the operator norm of a matrix, written as a subscript on the norm.

## Remarks

- The source states the three bounds together in Assumption 4, writing the particles as `\mathscr{X}_k`, the stochastic gradient as `v_k^i`, the full first variation as `D_m^iF` and the placeholder as `G`; this note keeps them together because they are one smoothness condition on the stochastic gradient, needed as a whole to tighten the variance term `$\Upsilon_k$` of [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]]. The source notes that the assumption is satisfied if the gradient is twice differentiable with a bounded second derivative, and that the factor $N$ appears because the contribution of each particle is $O(1/N)$ unless $i=j$.
- The condition is on the algorithm's estimator, not on the objective: it says how the stochastic gradient varies with the particles, over and above the unbiasedness of [[Stochastic gradient of the first variation]] and the smoothness of the objective in [[Bounded Lipschitz first variation with bounded second variation]]. Under the per-observation smoothness of [[Bounded per-observation first variation of the measure-valued objective]] part (ii), the mini-batch estimator meets it.
- The source uses the assumption only to tighten the bound on the variance term `$\Upsilon_k$` of Theorem 2 and the mini-batch size of Theorem 3; without it the results still hold with the looser term $\sigma_{\mathrm{v},k}^2\eta_k$.