---
type: result
summary: For a two-layer network trained by one-pass SGD, the empirical distribution of the neurons converges to the solution of the distributional dynamics, with a quantitative error bound.
rigor: proved
kind: theorem
provenance: published
source: "[[mei2018mean]]"
locator: "Theorem 3"
assumes: ["[[One-pass SGD]]"]
uses: ["[[Mean-field limit (definition)]]", "[[The mean-field risk is convex in the distribution of neurons]]"]
review: draft
---

Consider the two-layer network of [[Mean-field limit (definition)]] with unit $\upsilon$, and train it by [[One-pass SGD]] on the square loss. Let the step size at step $k$ be $\varepsilon\xi(k\varepsilon)$, where $\xi$ is bounded and Lipschitz with $\int_0^\infty\xi(t)\,\mathrm{d}t=\infty$. Assume that the unit is bounded and has a sub-Gaussian gradient, that the labels are bounded, and that the gradients of the potentials $V$ and $U$ are bounded and Lipschitz.

Let $\hat\rho_{m,t}$ be the empirical distribution of the neurons after $\lfloor t/\varepsilon\rfloor$ steps, and let $\rho_t$ be the solution of the distributional dynamics

$$\partial_t\rho_t=2\xi(t)\,\nabla_\theta\cdot\bigl(\rho_t\,\nabla_\theta\Psi(\theta;\rho_t)\bigr),\qquad \Psi(\theta;\rho)=V(\theta)+\int U(\theta,\theta')\,\rho(\mathrm{d}\theta') ,$$

with initial distribution $\rho_0$. Then, for every fixed $t\geq 0$, $\hat\rho_{m,t}$ converges weakly to $\rho_t$ almost surely along any sequence with $m\to\infty$, $\varepsilon\to0$, $m/\log(m/\varepsilon)\to\infty$ and $\varepsilon\log(m/\varepsilon)\to0$.

Moreover, for every function $h$ with $\lVert h\rVert_\infty\leq 1$ and Lipschitz constant at most one,

$$\sup_{k\leq T/\varepsilon}\left|\frac{1}{m}\sum_{j=1}^{m}h(\theta_j^k)-\int h(\theta)\,\rho_{k\varepsilon}(\mathrm{d}\theta)\right|\leq C\,\mathrm{e}^{CT}\,\operatorname{err}_{m,D}(\tau) ,$$

and the same bound holds with the population risk in place of the average of $h$, with probability at least $1-\mathrm{e}^{-\tau^2}$, where

$$\operatorname{err}_{m,D}(\tau)=\sqrt{1/m\vee\varepsilon}\left[\sqrt{D+\log(m/\varepsilon)}+\tau\right] .$$

> [!notation]
> - $\varepsilon$ — the step size before the time change.
> - $\xi$ — the time-change function that sets the step size.
> - $\Psi(\theta;\rho)$ — the potential seen by a neuron at $\theta$ when the distribution is $\rho$.
> - $T$ — the time horizon of the statement.
> - $h$ — a test function with uniform bound at most one and Lipschitz constant at most one.
> - $\tau$ — the parameter of the confidence bound.
> - $C$ — a constant that depends only on the bounds in the assumptions.
> - $\operatorname{err}_{m,D}$ — the error term of the bound.

## Proof

In the source, Section 7 and the Supplementary Information, by a propagation-of-chaos argument. The proof compares the empirical distribution with the solution of the PDE through a martingale decomposition and a coupling of the neurons.

## Remarks

The source writes the number of neurons as `N`, the unit as `σ_*`, the step-size function as `ξ`, and the test function as `f`. This note uses $m$, $\upsilon$ and $h$ to match the wiki's notation.

The error term grows as $\mathrm{e}^{CT}$ with the time horizon, so the bound is useful when the dynamics reaches a good solution quickly. The theorem also covers noisy SGD, after replacing the PDE by the diffusion equation of [[Noisy SGD converges to the regularized risk minimizer in the mean-field limit]].