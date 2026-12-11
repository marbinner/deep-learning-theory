---
type: result
summary: For a process with a drift and a Brownian diffusion term, a smooth function of time and state has a differential with an extra second-order term in the diffusion coefficient, which ordinary calculus does not have.
rigor: proved
kind: lemma
provenance: published
source: "[[berglund2021longtime]]"
locator: "Section 1.2.2, Eq. (1.2.21)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Stochastic calculus basics]]"]
review: draft
---

Let $(u_t)_{t \ge 0}$ be a scalar Itô process with $u_0$ independent of the Brownian motion, adapted drift $\alpha_t$ and diffusion coefficient $\beta_t$ such that $\int_0^t |\alpha_{t'}|\,\mathrm{d}t' < \infty$ and $\int_0^t \beta_{t'}^2\,\mathrm{d}t' < \infty$ almost surely for every $t \ge 0$, so that $\mathrm{d}u_t = \alpha_t\,\mathrm{d}t + \beta_t\,\mathrm{d}Z_t$ for a [[Standard Brownian motion]] $Z_t$, and let $h : [0, \infty) \times \mathbb{R} \to \mathbb{R}$ be continuously differentiable in its first argument and twice continuously differentiable in its second. Then

$$h(t, u_t) = h(0, u_0) + \int_0^t \partial_t h(t', u_{t'})\,\mathrm{d}t' + \int_0^t \partial_u h(t', u_{t'})\,\alpha_{t'}\,\mathrm{d}t' + \int_0^t \partial_u h(t', u_{t'})\,\beta_{t'}\,\mathrm{d}Z_{t'} + \frac{1}{2}\int_0^t \partial_u^2 h(t', u_{t'})\,\beta_{t'}^2\,\mathrm{d}t' .$$

In differential form this is

$$\mathrm{d}h(t, u_t) = \partial_t h(t, u_t)\,\mathrm{d}t + \partial_u h(t, u_t)\,\mathrm{d}u_t + \frac{1}{2}\,\partial_u^2 h(t, u_t)\,\beta_t^2\,\mathrm{d}t .$$

```quote
Let $u:[0,\infty)\times\mathbb{R}\to\mathbb{R},(t,x)\mapsto u(t,x)$ be
continuously differentiable with respect to $t$ and twice
continuously differentiable with respect to $x$. Then the
stochastic process $Y_{t}=u(t,X_{t})$ satisfies the equation [...]
```

> [!notation]
> - $u_t$ — the state of the process at time $t$; the source writes `X_t`.
> - $h$ — the function of time and state to which Itô's formula is applied; the source writes `u`.
> - $\alpha_t$ — the drift of the process at time $t$; the source writes `f_s`.
> - $\beta_t$ — the diffusion coefficient of the process at time $t$; the source writes `g_s`.

## Proof

The source proves the lemma by reducing it to elementary integrands and then to the case $u_t = Z_t$, writing $h(t, Z_t) - h(0, Z_0)$ over a partition as a Taylor sum, and showing that the sum of the squared increments converges to $t$ in $L^2$ (Section 1.2.2). The convergence is the same computation that gives the quadratic variation of Brownian motion, and it is where the second-order term comes from.

## Remarks

- The process is the general Itô process (1.2.17) of the source, of which an [[Ito diffusion|Itô diffusion]] is the time-homogeneous special case.
- The source writes the state `X_t`, the Brownian motion `W_t`, the drift `f_s`, the diffusion coefficient `g_s` and the function `u(t,x)`. Here the state is $u_t$, the Brownian motion is $Z_t$, the drift is $\alpha_t$, the diffusion coefficient is $\beta_t$ and the function is $h$, because $X$ is the matrix of training inputs, $f$ is the model's function and $u$ is the state.
- The formula is the chain rule with one extra term. The source records the mnemonic $\mathrm{d}t^2 = \mathrm{d}t\,\mathrm{d}Z_t = 0$ and $\mathrm{d}Z_t^2 = \mathrm{d}t$, so that the second-order term is $\frac{1}{2}\partial_u^2 h\,(\mathrm{d}u_t)^2$ (Remark after the lemma).
- The lemma is stated for a scalar state and a scalar Brownian motion. The source gives the multidimensional form in the same remark: for a function of several processes, the last term becomes $\frac{1}{2}\sum_{i,j}\partial^2_{u_i u_j}h\,\mathrm{d}u^{(i)}_t\,\mathrm{d}u^{(j)}_t$, with $\mathrm{d}u^{(i)}_t\,\mathrm{d}u^{(j)}_t = \beta^{(i)}_t \beta^{(j)}_t\,\mathrm{d}t$.
- The formula needs $h$ to be twice continuously differentiable in the state; the source's proof expands $h$ to second order and controls the remainder. It does not need $h$ to be bounded or to have compact support.
