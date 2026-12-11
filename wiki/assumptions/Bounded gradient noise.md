---
type: assumption
summary: The error of the stochastic gradient is centered and either almost surely bounded or sub-Gaussian, the noise condition under which Adam is proved to reach a stationary point.
axis: algorithm
source: "[[li2023convergence]]"
locator: "Assumption 3, Assumption 4"
review: draft
---

The stochastic gradient $g_t$ at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], is an unbiased estimate of the gradient of the objective at the current iterate, [[The stochastic gradient is unbiased|unbiased]], and its noise is controlled in one of two ways: either the error $\lVert g_t - \mathbb{E}[g_t] \rVert$ is almost surely bounded by a constant $\zeta$, or it is sub-Gaussian with a known scale $R_{\mathrm{sg}}$,

$$\mathbb{P}\bigl( \lVert g_t - \mathbb{E}[g_t] \rVert \ge s \bigr) \le 2\,\mathrm{e}^{-s^2 / (2 R_{\mathrm{sg}}^2)} \qquad \text{for all } s .$$

The almost surely bounded case implies the sub-Gaussian one, at the cost of a slightly worse rate in the sub-Gaussian case.

```quote
The gradient noise is centered and almost surely bounded. In particular, for some $\sigma\geq 0$ and all $t\geq 1$,

$\displaystyle\mathbb{E}_{t-1}[\nabla f(x_{t},\xi_{t})]=\nabla f(x_{t}),\quad\left\|\nabla f(x_{t},\xi_{t})-\nabla f(x_{t})\right\|\leq\sigma,\;a.s.,$
```

> [!notation]
> - $\zeta$ — the almost sure bound on the norm of the gradient noise.
> - $R_{\mathrm{sg}}$ — the sub-Gaussian scale of the gradient noise.
> - $s$ — a threshold on the norm of the gradient noise.

## Remarks

- The source writes the stochastic gradient as `\nabla f(x_t, \xi_t)` with `\xi_t` the draw at step $t` and conditions on the past draws with `\mathbb{E}_{t-1}`; the wiki writes $g_t$ and leaves the conditioning implicit. The source's `\sigma` is the noise bound; the wiki reserves $\sigma$ for the standard deviation of the label noise, so the bound is written $\zeta$ here.
- Both forms are stronger than the standard bounded-variance assumption $\mathbb{E}\, \lVert g_t - \mathbb{E}[g_t] \rVert^2 \le \zeta^2$; the source leaves the extension to bounded variance as future work, noting that bounded variance is the assumption of the lower bound of Arjevani et al. (2023) and that the argument reaches the deterministic case only with a batch size of order the inverse square of the target accuracy, while practical Adam has a batch size of constant order.
- The condition is on the noise of the gradient at the iterates of the run, not on the data distribution; it says nothing about how the noise varies across the parameter space beyond the bound or the sub-Gaussian tail.