---
type: paper
title: "Lower Bounds for Non-Convex Stochastic Optimization"
authors: [Yossi Arjevani, Yair Carmon, John C. Duchi, Dylan J. Foster, Nathan Srebro, Blake Woodworth]
year: 2023
venue: "Mathematical Programming, 199(1-2):165-214"
arxiv: "1912.02365"
doi: 10.1007/s10107-022-01822-7
summary: "Proves tight lower bounds for randomized stochastic first-order methods finding a stationary point of a smooth nonconvex function: epsilon to the minus four with bounded variance and epsilon to the minus three with mean-squared smoothness."
review: draft
---

## What it shows

- Studies randomized algorithms that query an unbiased stochastic first-order oracle for a smooth nonconvex function with bounded initial suboptimality, and proves that with bounded gradient variance every algorithm needs at least order $\Delta U \nu^2 \varepsilon^{-4}$ queries to find a point of expected gradient norm at most $\varepsilon$ (Theorem 3, Eq. (23)).
- Adds the mean-squared smoothness property of the stochastic gradient and proves the lower bound $\Delta \bar U \nu \varepsilon^{-3} + \nu^2 \varepsilon^{-2}$ queries (Theorem 3, Eq. (24)).
- Allows any number of simultaneous queries per round with a shared random seed, so the bounds apply to variance-reduction methods such as SPIDER and SNVRG (Section 2 and Theorem 3).
- Matches known upper bounds up to constants: SGD is minimax optimal in the bounded-variance model, and variance-reduction methods are optimal under mean-squared smoothness (Section 1.1).

> [!notation]
> - $\Delta$ — the bound on the initial suboptimality of the objective.
> - $U$ — the Lipschitz constant of the gradient of the objective.
> - $\bar U$ — the mean-squared smoothness constant of the stochastic gradient.
> - $\nu$ — the square root of the variance bound of the stochastic gradient.
> - $\varepsilon$ — the target accuracy on the expected gradient norm.

## Limits

- The lower bounds are for first-order stationary points, measured by the gradient norm; they do not address second-order stationary points or higher-order algorithms (Section 6).
- The mean-squared-smooth lower bound allows any number of simultaneous queries but leaves open whether the $\varepsilon^{-3}$ rate is achievable with a single query (Section 6).
- The paper does not extend its bounds to almost-surely bounded gradient noise or almost-surely smooth stochastic gradients, and states that these extensions are open (Section 6).
- The hard instances are synthetic distributions over smooth functions; the results do not show that a particular neural-network training problem attains the lower bound.
