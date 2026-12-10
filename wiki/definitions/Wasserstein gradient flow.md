---
type: definition
kind: procedure
summary: The gradient flow of a functional of a probability distribution, in which the distribution moves by a velocity field that is a minimal-norm subgradient of its differential, under the continuity equation.
axis: algorithm
source: "[[chizat2018global]]"
locator: "Definition 2.4"
review: draft
---

A **Wasserstein gradient flow** of a functional $F$ on the space of probability distributions is a curve $(\rho_t)$ of distributions with finite second moment on a time interval $[0,T[$ that moves by the continuity equation, in the distributional sense,

$$\partial_t \rho_t = -\mathrm{div}\bigl(v_t \, \rho_t\bigr), \qquad v_t \in -\partial F'(\rho_t) ,$$

where $F'(\rho)$ is the differential of $F$ at $\rho$, represented by a function on the parameter space — the source writes it out in the quote below — and $\partial F'(\rho)$ is its subdifferential with respect to the [[Wasserstein distance]] $W_2$: the velocity field $v_t$ is a minimal-norm subgradient of $F'(\rho_t)$. The equation says that mass is conserved and moves with velocity $v_t$, and the choice of $v_t$ makes the flow a gradient flow of $F$ in the geometry of $W_2$.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space.
> - $v_t$ — the velocity field: the velocity of the mass at each point of the parameter space at time $t$.
> - $F$ — the measure-valued objective at the distribution $\rho$; $F_m$ is the same objective for the empirical distribution of $m$ particles.
> - $W_2$ — the 2-Wasserstein distance between two probability distributions.
> - $\mathrm{div}$ — the divergence with respect to the parameter variable.
> - $\tau$ — the small time step of the informal step of the flow in the source's Eq. (10).
> - $T$ — the end of the time interval $[0,T[$ on which the flow is defined.

```quote
The differential of $F$ evaluated at $\mu\in\mathcal{M}(\Omega)$ is represented by the function $F^{\prime}(\mu):\Omega\to\mathbb{R}$ defined as
$$F^{\prime}(\mu)(u):=\left\langle R^{\prime}\left(\int\Phi\mathrm{d}\mu\right),\Phi(u)\right\rangle+V(u).$$
[...]
A Wasserstein gradient flow for the functional $F$ on a time interval ${[0,T[}$ is an absolutely continuous path $(\mu_{t})_{t\in{[0,T[}}$ in $\mathcal{P}_{2}(\Omega)$ that satisfies, distributionally on ${[0,T[}\times\Omega^{d}$, $$\partial_{t}\mu_{t}=-\mathrm{div}(v_{t}\mu_{t})\quad\text{where}\quad v_{t}\in-\partial F^{\prime}(\mu_{t}).$$
```

## Remarks

- For the two-layer distributional dynamics of [[mei2018mean]], a small step of size $\xi(t)\tau$ approximately minimizes $R(\rho) + \frac{1}{2\xi(t)\tau} W_2(\rho, \rho_t)^2$ over distributions $\rho$ ([[mei2018mean]], Eq. (10)): the flow trades a decrease of the functional against a small move in the geometry of $W_2$. Eq. (10) is the source's informal statement for its PDE, not a property every Wasserstein gradient flow has.
- A distribution $\rho$ is stationary for the flow if and only if $0$ belongs to the subdifferential of $F'(\rho)$ at $\rho$-almost every point of its support ([[chizat2018global]], Section 3.1). Stationary distributions need not be global minimizers of $F$; [[A separating particle gradient flow converges to a global minimizer]] gives conditions under which a flow that converges does reach one.
- The source writes the distribution as `μ` and the domain as `\Omega`; this note writes the distribution as $\rho$, as [[Mean-field limit (definition)]] and [[The many-particle limit is a Wasserstein gradient flow]] do, and keeps the other two.
- A [[Particle gradient flow|particle gradient flow]] of $m$ particles is a special case: the empirical distribution of the particles is a Wasserstein gradient flow of the same functional ([[chizat2018global]], Proposition B.1). [[The many-particle limit is a Wasserstein gradient flow]] is the corresponding statement for the limit $m\to\infty$: the empirical distributions of a sequence of particle flows converge to the Wasserstein gradient flow of the limit functional.
