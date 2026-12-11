---
type: assumption
summary: The coefficients of the stochastic interpolant are continuously differentiable, interpolate the two endpoints, and the endpoint densities are continuously differentiable.
axis: objective
source: "[[albergo2022building]]"
locator: "Appendix B, Assumption B.1"
review: draft
---

Let $x_t = I_t(x_0, x_1)$ be the stochastic interpolant between two draws $x_0$ and $x_1$ from densities $\rho_0$ and $\rho_1$. Suppose the endpoint densities $\rho_0$ and $\rho_1$ are continuously differentiable in $x$, the interpolant is continuously differentiable in $(t, x_0, x_1)$, is surjective for all $t \in [0,1]$ and satisfies the boundary condition (4) of the source,

$$I_{t=0}(x_0, x_1) = x_0 \qquad \text{and} \qquad I_{t=1}(x_0, x_1) = x_1,$$

the square-integrability condition (7) of the source,

$$\mathbb{E}\big[|\partial_t I_t(x_0, x_1)|^2\big] < \infty,$$

and for all $t \in [0,1]$ the two integrability conditions (B.1) hold, in which the Fourier transform of the law of the interpolant and of its time derivative are integrable in the frequency $k$. Surjectivity is the standing assumption of the source's main text (Section 1.2), next to the assumptions that the endpoint densities are absolutely continuous with respect to the Lebesgue measure and need not be positive everywhere; the proof of the source's Proposition 1 relies on it.

```quote
The densities $\rho_{0}(x)$ and $\rho_{1}(x)$ are continuously differentiable in $x$; $I_{t}(x_{0},x_{1})$ is continuously differentiable in $(t,x_{0},x_{1})$ and satisfies (4) and (7); and for all $t\in[0,1]$ we have [...] This structural assumption guarantees that the stochastic interpolant $x_{t}$ has a probability density and a probability current.
```

> [!notation]
> - $\rho$ — the density of a distribution, as a function of the point: $\rho_0$ and $\rho_1$ are the endpoint densities of the interpolant.

## Remarks

- The source proves that the assumption holds, for instance, when $\rho_0$ and $\rho_1$ are Gaussian mixture densities and the interpolant is affine in the two endpoints, with coefficients that are continuously differentiable and interpolate the endpoints monotonically.
- The assumption is stated in Appendix B of the source, next to the proof of Proposition 1; the first statement of that proposition remains true if the expectation over $t$ is taken under any probability density that is positive on $[0,1]$.
- The source does not require the endpoint densities to be positive everywhere; its main text (Section 1.2) requires them to be absolutely continuous with respect to the Lebesgue measure, and it assumes there that the interpolant is surjective for all $t \in [0,1]$.