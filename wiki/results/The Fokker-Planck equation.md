---
type: result
summary: The marginal density of a diffusion solves a partial differential equation in which the drift transports the density and the diffusion spreads it, the adjoint of the generator applied to the density.
rigor: proved
kind: theorem
provenance: published
source: "[[berglund2021longtime]]"
locator: "Section 1.3.4, Eqs. (1.3.72) and (1.3.77)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Marginal density of a diffusion]]"]
about: ["[[Stochastic calculus basics]]"]
review: draft
---

Let $(u_t)_{t \ge 0}$ be an [[Ito diffusion|Itô diffusion]] with drift $a(u) \in \mathbb{R}^n$ and diffusion coefficient $g(u) \in \mathbb{R}^{n \times m}$, driven by an $m$-dimensional [[Standard Brownian motion]], and suppose that it admits a smooth transition density. Then its [[Marginal density of a diffusion|marginal density]] $\rho(t,u)$ satisfies the **Fokker–Planck equation**

$$\frac{\partial \rho}{\partial t}(t,u) = -\sum_{i=1}^{n} \frac{\partial}{\partial u_i}\bigl(a_i(u)\,\rho(t,u)\bigr) + \frac{1}{2}\sum_{i,j=1}^{n} \frac{\partial^2}{\partial u_i\,\partial u_j}\Bigl[\bigl(g(u)\,g(u)^\top\bigr)_{ij}\,\rho(t,u)\Bigr] .$$

```quote
Assume the distribution of $X_{0}$ admits a density $\rho$ with respect to
Lebesgue measure. Then $X_{t}$ has the density [...] Applying Kolmogorov's forward equation (1.3.73), one
obtains the Fokker–Planck equation [...]
```

> [!notation]
> - $G$ — the infinitesimal generator of the diffusion, the second-order differential operator displayed in the Proof.
> - $A$ — the adjoint of the generator in $L^2$, the operator on the right-hand side of the Fokker–Planck equation.
> - $\psi$ — a smooth test function of the state, on which the generator acts.

## Proof

The source proves the forward Kolmogorov equation for the transition density by integrating Dynkin's formula over time, differentiating with respect to $t$, and integrating by parts twice to move the generator from the test function onto the density (Section 1.3.4). The adjoint of the generator is Eq. (1.3.72),

$$(A \psi)(u) = \frac{1}{2}\sum_{i,j=1}^{n} \frac{\partial^2}{\partial u_i\,\partial u_j}\bigl((g g^\top)_{ij}\psi\bigr)(u) - \sum_{i=1}^{n} \frac{\partial}{\partial u_i}\bigl(a_i \psi\bigr)(u),$$

and substituting it into $\partial_t \rho = A \rho$ gives the displayed equation. The passage from the transition density to the marginal density is Eq. (1.3.76): the marginal is the transition density averaged over the initial density.

## Remarks

- The source writes the state `y`, the drift `f` and the diffusion coefficient `g`; here the state is $u$ and the drift is $a$, because $x$ and $y$ are an input and a label throughout the wiki and $f$ is the model's function. The source writes the generator `\mathscr{L}`; here it is $G$, and its adjoint $A$.
- For a deterministic ordinary differential equation, $g = 0$ and the equation reduces to the continuity equation $\partial_t \rho = -\nabla \cdot (a\rho)$, which transports the density without spreading it (Section 4 of [[winther2026introduction]]).
- The equation is stated under the hypothesis that the transition density exists and is smooth; the source does not prove that it does. When the diffusion is degenerate, the density may not exist, and the equation is not available.
- The source's generator is $G = \sum_i a_i \partial_{u_i} + \frac{1}{2}\sum_{i,j}(gg^\top)_{ij}\partial^2_{u_i u_j}$ (Section 1.3.2), so the first term of the Fokker–Planck equation is the transport by the drift and the second is the diffusion.
