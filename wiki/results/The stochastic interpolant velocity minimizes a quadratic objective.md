---
type: result
summary: Under the standing assumption of the source, the velocity of the stochastic interpolant is the unique minimizer of a quadratic objective that needs only samples of the endpoints and of the time.
rigor: proved
kind: proposition
provenance: published
source: "[[albergo2022building]]"
locator: "Proposition 1"
about: ["[[Flow matching]]"]
assumes: ["[[Interpolating coefficients for the stochastic interpolant]]"]
independent-of: [target, initialization, algorithm, regime]
review: draft
---

Let $x_0$ and $x_1$ be independent draws from the endpoint densities $\rho_0$ and $\rho_1$, and let $x_t = I_t(x_0, x_1)$ be the stochastic interpolant, with $I_t$ satisfying the boundary and regularity conditions of [[Interpolating coefficients for the stochastic interpolant]]. Then $x_t$ has a probability density $\rho_t$ that satisfies the continuity equation with a velocity $v_t$, defined as $j_t/\rho_t$ where $\rho_t > 0$ and $0$ elsewhere (Eq. (15) of the source), and $v_t$ is the unique minimizer over candidate velocities $\hat v_t$ of the quadratic objective

$$G(\hat v) = \mathbb{E}\left[ \lVert \hat v_t(I_t(x_0, x_1)) \rVert^2 - 2 \, \partial_t I_t(x_0, x_1) \cdot \hat v_t(I_t(x_0, x_1)) \right],$$

where the expectation is over $t$ uniform on $[0,1]$ and the two endpoints. The uniqueness is of the minimizer at all $(t, x)$ where the density $\rho_t$ is positive, which is where the velocity is nonzero: the source says the density and the probability current have the same support, so the minimizer is unique there and given by (15). The minimum value is

$$G(v) = -\mathbb{E}\big[\lVert v_t(I_t(x_0, x_1)) \rVert^2\big] = -\int_0^1 \int_{\mathbb{R}^d} \lVert v_t(x) \rVert^2 \rho_t(x) \, \mathrm{d}x \, \mathrm{d}t > -\infty.$$

The objective is a regression: its minimizer is found by drawing $t$, $x_0$ and $x_1$ and fitting $\hat v_t$ at the point $I_t(x_0, x_1)$ to the target $\partial_t I_t(x_0, x_1)$, with no simulation of the flow.

```quote
The stochastic interpolant $x_{t}$ defined in (6) with $I_{t}(x_{0},x_{1})$ satisfying (4) has a probability density $\rho_{t}(x)$ that satisfies the continuity equation (3) with a velocity $v_{t}(x)$ which is the unique minimizer over $\hat{v}_{t}(x)$ of the objective [...] In addition the minimum value of this objective is given by [...]
```

> [!notation]
> - $\rho$ — the density of a distribution, as a function of the point: $\rho_0$ and $\rho_1$ are the endpoint densities of the interpolant.
> - $G$ — the quadratic objective that the velocity of the interpolant minimizes.
> - $\hat{v}$ — an estimated velocity field, the argument of the objective.
> - $v$ — the velocity field of the flow, the object the method regresses onto or that the interpolant has.

## Proof

The source proves it in Appendix B under its Assumption B.1: the density $\rho_t$ of the interpolant exists under the integrability conditions, its time derivative is computed from the continuity equation, and the objective $G$ is a convex quadratic in $\hat v_t$ whose first-order condition identifies the minimizer with the velocity of the interpolant.

## Remarks

- The statement is about the velocity of the interpolant itself, not about a network trained on the objective; the source trains the network by stochastic gradient descent on an empirical version of $G$.
- The first statement of the proposition remains true if the expectation over $t$ is taken under any probability density that is positive on $[0,1]$, as the source notes next to the proposition.
- The source connects this objective to the score of diffusion models in its Proposition 4, stated for the standard Gaussian base and the trigonometric interpolant, and to optimal transport in its Proposition D.2: under the assumptions that the optimal density is interpolable and that the dynamic problem has a classical solution, a maximizer of the max-min problem $\max_{\hat I}\min_{\hat v} G(\hat v)$ over the interpolant gives the optimal transport path.