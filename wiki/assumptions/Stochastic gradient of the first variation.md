---
type: assumption
summary: The stochastic gradient of the first variation of the measure-valued objective is an unbiased estimate of the full first variation at the current particles, with a variance that may grow with the iteration.
axis: algorithm
source: "[[suzuki2023convergence]]"
locator: "Section 2.2, Eq. (6)"
review: draft
---

Let $G$ be a measure-valued objective with first variation $V[\rho]$ at a distribution $\rho$, let $\hat\rho_k$ be the empirical distribution of a finite system of $N$ particles at an iteration $k$ of a discretized mean-field Langevin dynamics, and let $\theta$ be the particle parameter at which the first variation is evaluated. The condition holds if the stochastic gradient $v_k$ used at that iteration is an unbiased estimate of the full first variation at the current particles,

$$\mathbb{E}\bigl[v_k\mid\hat\rho_k\bigr]=\nabla V[\hat\rho_k](\theta),$$

and its variance is finite,

$$\sigma_{\mathrm{v},k}^2:=\mathbb{E}\bigl\lVert v_k-\nabla V[\hat\rho_k](\theta)\bigr\rVert^2<\infty,$$

where the expectation is over the randomness $\omega_k$ that generates $v_k$, which may depend on the history of the particles. The variance may depend on the iteration $k$ and on the history; a full-gradient step is the case $\sigma_{\mathrm{v},k}=0$.

```quote
where $\eta_{k}>0$ is the step size, $\xi^{i}_{k}$ is an i.i.d. standard normal random variable $\xi_{k}^{i}\sim N(0,I)$, and
$v_{k}^{i}=v_{k}^{i}(\mathscr{X}_{0:k},\omega_{k}^{i})$ is a stochastic approximation of $\nabla\frac{\delta F(\mu_{k})}{\delta\mu}(X_{k}^{i})$
where $\omega_{k}=(\omega_{k}^{i})_{i=1}^{N}$ is a random variable generating the randomness of stochastic gradient.
$v_{k}^{i}$ can depend on the history $\mathscr{X}_{0:k}=(\mathscr{X}_{0},\dots,\mathscr{X}_{k})$, and $\mathbb{E}_{\omega_{k}^{i}}[v_{k}^{i}|\mathscr{X}_{0:k}]=\nabla\frac{\delta F(\mu_{k})}{\delta\mu}(X_{k}^{i})$.
```

> [!notation]
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution, a function of the particle parameter.
> - $\rho$ — a probability distribution on the parameter space.
> - $\hat\rho$ — the empirical distribution of the finite system of particles at an iteration; subscripts name the iteration.
> - $N$ — the number of particles of the finite system; the wiki's `m` is the width of a layer, so this note writes the source's `N`.
> - $v$ — the stochastic gradient of the first variation at one particle; its subscript names the iteration, and it may depend on the history of the particles and on a random draw.
> - $\omega$ — the random draw that generates the stochastic gradient; its subscript names the iteration.
> - $\sigma_{\mathrm{v}}$ — the standard deviation of the stochastic gradient, the square root of its variance; its subscript names the gradient as that of the first variation, and the iteration enters as a second, italic subscript, as the source writes `\sigma_{v,k}`; the wiki's `\sigma` is reserved, so the subscript is upright.
> - $\xi$ — a standard Gaussian noise vector, independent across particles and iterations.

## Remarks

- The source states the unbiasedness together with the update rule of the discretized dynamics (Eq. (6)), writing the particles as `X`, their empirical distribution as `\mu`, the stochastic gradient as `v_k^i` and its randomness as `\omega_k`; this note keeps the condition on the estimator alone, because the step size and the Gaussian noise are part of the algorithm the results are stated for, not of the estimator. The three estimators of the source — the full gradient, the mini-batch average of per-observation first variations, and the [[Stochastic variance reduced gradient|SVRG]] control variate — all meet it.
- Unlike [[Bounded variance of the stochastic gradient]], which bounds the variance by a constant at every parameter, the variance here may grow with the iteration and the history; the results of [[suzuki2023convergence]] carry $\sigma_{\mathrm{v},k}$ through the bounds and specialize it for each estimator (for the mini-batch estimator, $\sigma_{\mathrm{v},k}^2\le R_{\mathrm{po}}^2/B$ under a bounded per-observation gradient).
- The source's Section 2.2 also allows the stochastic gradient to depend on the history of the particles, which the SVRG estimator does through its anchor point; the unbiasedness is conditional on the history.