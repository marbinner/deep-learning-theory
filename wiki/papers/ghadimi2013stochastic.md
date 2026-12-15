---
type: paper
title: "Stochastic First- and Zeroth-order Methods for Nonconvex Stochastic Programming"
authors: [Saeed Ghadimi, Guanghui Lan]
year: 2013
venue: "SIAM Journal on Optimization, 23(4):2341-2368"
arxiv: "1309.5549"
doi: 10.1137/120880811
summary: Introduces the randomized stochastic gradient method, proves its complexity for computing an approximate stationary point of a smooth nonconvex objective, and extends it to zeroth-order and two-phase variants.
review: draft
---

## What it shows

- Introduces the randomized stochastic gradient (RSG) method, whose inputs include the step sizes and a probability mass function `P_R` (Section 2.1); in Theorem 1 it analyzes the choice with step sizes below `2/L` and probabilities proportional to the weights `2γ_k - Lγ_k^2`.
- Bounds the expected squared gradient norm at the returned iterate by the initial suboptimality gap and the variance of the stochastic gradient divided by the accumulated step-size weights, and derives the explicit rate $O(1/N + \sigma/\sqrt{N})$ with a constant step size (Theorem 1(a) and Corollary 2).
- Shows that the same method finds a point of expected squared gradient at most $\varepsilon$ in $O(1/\varepsilon^2)$ iterations on a smooth nonconvex objective (the Introduction, where the complexity is stated; the bound also follows from Corollary 2, Eq. (2.14), by solving for $N$).
- Introduces a two-phase variant that runs RSG several times and selects a candidate by an estimated gradient norm, with a bound on the number of oracle calls to reach an $(\varepsilon, \Lambda)$-solution (Theorem 4 and Corollary 5).
- Specializes the method to stochastic zeroth-order oracles through Gaussian smoothing and proves rates that grow with the dimension (Theorem 6, Theorem 7, Corollary 8 and Theorem 9).

> [!notation]
> - $N$ — the number of iterations of the method.
> - $\varepsilon$ — the target accuracy on the expected squared gradient norm.
> - $\Lambda$ — the failure probability of the high-probability bound.

## Limits

- The analysis assumes the objective is differentiable with a Lipschitz gradient and bounded from below, and that the stochastic gradient oracle is unbiased with variance bounded by a constant at every iterate $x_k$ (Assumption A1, for every $k \ge 1$); it does not handle heavy-tailed noise with infinite variance or non-smooth objectives.
- The guarantee is on the expected squared gradient norm at a randomly selected iterate, not on the distance to a minimizer and not on the loss that the returned point attains; the source says that a small gradient says the method visits a nearly stationary point.
- The source does not prove a lower bound for the nonconvex complexity; it cites the known deterministic lower bound for gradient descent and the standard convex stochastic bound.
