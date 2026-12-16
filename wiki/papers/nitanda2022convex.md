---
type: paper
title: "Convex Analysis of the Mean Field Langevin Dynamics"
authors: [Atsushi Nitanda, Denny Wu, Taiji Suzuki]
year: 2022
venue: AISTATS 2022
arxiv: "2201.10469"
doi:
summary: Gives a self-contained convergence-rate analysis of mean-field Langevin dynamics in continuous and discrete time using a proximal Gibbs distribution.
review: draft
---

## What it shows

- Formulates the problem as minimizing a convex measure-valued objective plus entropy, and introduces the proximal Gibbs distribution `p_q\propto\exp(-(\delta F/\delta q)/\lambda)` and the strong-convexity inequalities with respect to the KL divergence that play the role of a gradient norm and a distance to the optimum (Section 2 and Proposition 1).
- Proves that in continuous time the objective gap decays exponentially under a log-Sobolev inequality on the proximal Gibbs distribution, with rate `2\alpha\lambda` (Theorem 1).
- Proves that the discrete-time noisy gradient recursion has a linear convergence rate up to a discretization error `\delta_\eta`, and derives an iteration complexity for mean-field neural networks (Theorem 2, Lemma 1 and Corollary 2).
- Shows that for the empirical risk minimization problem the duality gap between `q` and the dual variable `g_q` is `\lambda\mathrm{KL}(q\|p_q)`, where `p_q` is the proximal Gibbs distribution, and relates `p_q` to `g_q` through the round trip `q\to g_q\to q_{g_q}\propto p_q` (Theorem 3).

## Limits

The exponential rate and the discrete-time guarantee both require the log-Sobolev inequality of Assumption 2, and the rate depends exponentially on the inverse temperature through the log-Sobolev constant. The source notes that finite-particle error from Mei et al. grows exponentially with the time horizon and may not be negligible, and names weaker isoperimetric conditions and the exponential dependence on the inverse temperature as directions for future work.
