---
type: paper
title: "Mean-Field Langevin Dynamics and Energy Landscape of Neural Networks"
authors: [Kaitong Hu, Zhenjie Ren, David Šiška, Łukasz Szpruch]
year: 2021
venue: Annales de l'Institut Henri Poincaré, Probabilités et Statistiques
arxiv: "1905.07769"
doi: 10.1214/20-AIHP1140
summary: Studies mean-field Langevin dynamics as the Wasserstein gradient flow of a convex energy plus entropy, characterizes its minimizer by a first-order condition, and proves convergence of the marginal law to it.
review: draft
---

## What it shows

- Lifts a non-convex finite-dimensional training problem, such as the risk of a one-hidden-layer network, to a convex functional `F` on probability measures, and adds a relative entropy term to form the free energy `V^\sigma(m)=F(m)+\frac{\sigma^2}{2}H(m)` with respect to a Gibbs measure `g=\mathrm{e}^{-U}` (Assumption 2.1 and Section 1).
- Proves that the objective is convex in the distribution, that the finite-particle optimum is within order `1/N` of the mean-field optimum under a bound on the first two functional derivatives (Theorem 2.4), and that the free energy has a unique minimizer characterized by the first-order condition `\delta F/\delta m+\frac{\sigma^2}{2}\log m+\frac{\sigma^2}{2}U=\text{constant}` (Proposition 2.5).
- Writes the mean-field Langevin dynamics as a McKean–Vlasov stochastic differential equation and as a `2`-Wasserstein gradient flow, proves the free-energy dissipation identity (Theorem 2.9), and shows that the laws of the dynamics converge in `W_2` to the unique free-energy minimizer under Assumptions 2.1, 2.2 and 2.7 (Theorem 2.11).
- Shows that the objective admits a finite-particle lifting for one-hidden-layer networks with a bounded smooth activation and compactly supported data (Assumption 3.2 and Corollary 3.3).

## Limits

The convergence in `W_2` is not quantitative; a rate requires extra conditions on the coefficients (Remark 2.12). The assumptions require smooth bounded derivatives of the objective and a confining reference potential. The finite-particle bound of Theorem 2.4 is for the optimization problem, not a propagation-of-chaos bound for the dynamics.
