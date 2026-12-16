---
type: paper
title: "Stochastic methods for solving high-dimensional partial differential equations"
authors: [Marie Billaud-Friess, Arthur Macherey, Anthony Nouy, Clémentine Prieur]
year: 2020
venue: "Monte Carlo and Quasi-Monte Carlo Methods (MCQMC 2018), Springer Proceedings in Mathematics & Statistics, vol 324, Springer, Cham, pp. 125-141"
arxiv: "1905.05423"
doi: 10.1007/978-3-030-43465-6_6
summary: "Stochastic solvers for a linear elliptic PDE: the Feynman-Kac formula turns the solution at a point into a Monte Carlo expectation at a cost of order the accuracy to the minus four, and a control variates algorithm converges geometrically."
review: draft
---

The paper studies stochastic methods for one linear second-order elliptic partial differential equation with Dirichlet boundary condition in a bounded domain of $\mathbb{R}^d$ (Eq. (1)), the generator (2) of the diffusion it is associated with. The Feynman–Kac formula (Theorem 2.1) represents the solution at a point as an expectation over the paths of the diffusion, which a Monte Carlo method estimates from Euler–Maruyama samples (Eq. (6)); the error splits into a time-integration term and a Monte Carlo term (Eq. (7)), and the complexity of one pointwise evaluation at root mean squared accuracy $\varepsilon$ is $O(\varepsilon^{-4})$. The paper's own contribution is a sequential control variates algorithm (Algorithm 2.3) that uses the current approximation as a control variate for the next, combined with adaptive sparse polynomial interpolation (Section 3): Theorem 2.4 bounds the expected error at the interpolation points by a geometric recursion with a threshold, and Corollary 2.5 lifts the bound to the $L^\infty$ norm through the Lebesgue constant of the interpolation space.

## What it shows

- The Feynman–Kac representation (Theorem 2.1): under hypotheses (H1)–(H4), the elliptic problem has a unique solution in the space of functions continuous on the closure and twice continuously differentiable inside, and it equals the expectation of a functional of the diffusion evaluated at the exit time of the domain (Eq. (4)); hypothesis (H5), the exterior cone condition, is added later and with (H4) implies (H1).
- The error split and the complexity (Section 2.1, Eq. (7) and the paragraph after it): the time-integration error tends to zero, improvable to order the step size to the one half with differentiability assumptions on the boundary; the Monte Carlo error has standard deviation of order the number of paths to the minus one half; the complexity of a pointwise evaluation at accuracy $\varepsilon$ is $O(\varepsilon^{-4})$, reducible to $O(\varepsilon^{-3})$ with boundary corrections.
- The sequential control variates algorithm (Algorithm 2.3, from [14, 15]): at each step the residual problem is solved by Monte Carlo and interpolated in the finite-dimensional space $\mathcal{V}_\Lambda$ of trial functions, and the approximation is updated by the interpolation of the residual.
- The convergence of the algorithm (Theorem 2.4 and Corollary 2.5): under (H2)–(H5) the expected error at the interpolation points obeys a geometric recursion whose ratio is $C(\Delta t, \mathcal{V}_\Lambda)$; when $C(\Delta t, \mathcal{V}_\Lambda) < 1$, which holds for $\Delta t$ small enough, the error converges geometrically up to a threshold $C_1(\Delta t, \mathcal{V}_\Lambda)/(1 - C(\Delta t, \mathcal{V}_\Lambda))$ set by the time-integration errors of the basis functions and the interpolation error of the solution; Corollary 2.5 adds the Lebesgue constant of the interpolation space for the $L^\infty$ bound.
- Numerical experiments (Section 4): on a test problem in five dimensions with an exact solution, the geometric convergence of Algorithm 2.3 up to a threshold is observed, faster for larger $M$ and smaller $\Delta t$ (Figure 1); the convergence of the full algorithm of Section 4, which combines the control variates with adaptive sparse interpolation, is left to future work (Conclusions).

## Limits

- The PDE is linear with a second-order elliptic operator; the nonlinear parabolic equations that the deep BSDE method of [[han2018solving]] treats are not in its scope, and the Feynman–Kac representation used here is the linear one.
- The error bounds are on the expected error at interpolation points (Theorem 2.4) or in $L^\infty$ up to the Lebesgue constant (Corollary 2.5); the threshold term does not vanish with the number of iterations, so the accuracy is limited by the time discretization and by the interpolation space.
- The convergence proof of the combined algorithm of Section 4 (sequential control variates plus adaptive sparse interpolation) is not given: the Conclusions say its proof is left to future work.
- The numerical experiments are in twenty dimensions at most, with a manufactured exact solution; nothing is reported at the dimensions where the curse of dimensionality bites.

> [!notation]
> - $\varepsilon$ — the precision asked of a pointwise evaluation: its root mean squared error.
> - $\Lambda$ and $V_\Lambda$ — the index of the interpolation space of trial functions used by the algorithm, and the space itself.
> - $\Delta$ — the step of the Euler–Maruyama scheme and the Brownian increments, as in $\Delta t$ and $\Delta W_{n}$.
> - $C$ — a constant of the error recursion, $C_1$ the threshold constant; the paper writes them `C` and `C_1`.
> - $M$ — the number of independent Monte Carlo samples of the scheme at each step of the algorithm.