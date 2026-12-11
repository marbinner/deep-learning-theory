---
type: result
summary: A density that the adjoint of the generator annihilates does not change with time, so it is the stationary density of the diffusion.
rigor: proved
kind: corollary
provenance: published
source: "[[berglund2021longtime]]"
locator: "Section 1.3.4, Corollary"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Marginal density of a diffusion]]"]
about: ["[[Stochastic calculus basics]]"]
review: draft
---

Let $(u_t)_{t \ge 0}$ be a diffusion whose [[Marginal density of a diffusion|marginal density]] satisfies [[The Fokker-Planck equation]], and let $\rho_0$ be the density of a probability measure with $A \rho_0 = 0$, where $A$ is the adjoint of the generator. Then $\rho_0$ is a **stationary density** of the diffusion: if the distribution of $u_0$ has density $\rho_0$, then $u_t$ has density $\rho_0$ for every $t \ge 0$.

```quote
If $\rho_{0}(y)$ is the density of a probability measure satisfying
${\mathscr{L}}^{\dagger}\rho_{0}=0$, then $\rho_{0}$ is a stationnary measure of the
diffusion. In other words, if the distribution of $X_{0}$ admits the density
$\rho_{0}$, then $X_{t}$ admits the density $\rho_{0}$ for all $t\mathbin{\geqslant}0$.
```

> [!notation]
> - $V$ — the potential of the gradient diffusion: a function of the state, bounded below, whose gradient is the drift.

## Proof

The Fokker–Planck equation says that the marginal density evolves as $\partial_t \rho = A \rho$. If $A \rho_0 = 0$, the right-hand side vanishes, so $\rho(t, \cdot) = \rho_0$ is a solution with initial condition $\rho_0$, and the density does not change with time (Section 1.3.4).

## Remarks

- The source writes the adjoint generator `\mathscr{L}^{\dagger}` and the density `\rho_0(y)`; here the generator is $G$ and the state is $u$, as in [[The Fokker-Planck equation]].
- The corollary gives a stationary density, not uniqueness: it says that a density annihilated by the adjoint is stationary, and it does not say that every stationary density is of that form, nor that the diffusion converges to it. The source treats invariant measures and their existence in its Chapter 2.
- The condition $A \rho_0 = 0$ is the stationary Fokker–Planck equation. For the gradient diffusion $\mathrm{d}u_t = -\nabla V(u_t)\,\mathrm{d}t + \sqrt{2}\,\mathrm{d}Z_t$ with $V$ bounded below and $\int \mathrm{e}^{-V(u)}\,\mathrm{d}u < \infty$, the density proportional to $\exp(-V)$ satisfies it (Section 2.1.1 of the source).
