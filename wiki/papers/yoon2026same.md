---
type: paper
title: "On Same-Sample and Independent-Sample Stochastic Extragradient for Monotone Variational Inequalities"
authors: [TaeHo Yoon, Nicolas Loizou]
year: 2026
venue: "arXiv preprint arXiv:2608.06182"
arxiv: "2608.06182"
summary: Compares same-sample and independent-sample stochastic extragradient for monotone variational inequalities, showing different assumptions and neither sampling rule uniformly dominates the other.
review: draft
---

## What it shows

- Section 1.1: defines independent-sample SEG (I-SEG), which draws independent indices for the extrapolation and update steps, and same-sample SEG (S-SEG), which reuses the same index in both steps.
- Section 1.1 and Figure 1: the two variants can follow entirely different trajectories on two-dimensional stochastic monotone VIPs; one can be unstable while the other converges, and the roles reverse across two examples, so neither sampling rule uniformly dominates the other.
- Theorems 3.3 and 3.4 and Corollary 3.5: both variants have high-probability restricted-gap convergence under their respective assumptions and symmetric square-summable step sizes; Proposition 2.11 gives an expected gap rate for S-SEG on compact domains with nonincreasing step sizes.
- Section 4.2, Theorem 4.2: there exists a uniformly Lipschitz stochastic monotone VIP on which S-SEG diverges to infinity almost surely under the asymmetric DSEG step-size rule that gives almost-sure convergence for I-SEG (Proposition 2.17).
- Section 2.2.3: for S-SEG the shared sample creates a nonzero bias term because the sampled operator at the extrapolated point is no longer unbiased for the mean operator at that point once the sample is conditioned on the extrapolated point.

## Limits

- The positive and negative results are for stochastic extragradient on variational inequalities and for S-SEG/I-SEG, not for alternating gradient descent-ascent with independent per-player minibatches.
- The divergence counterexamples use particular linear monotone operators on $\mathbb{R}^2$ and specific step-size rules; they do not characterize all step-size choices or all games.
- The paper leaves open whether some other step-size rule can rescue the nonconvergence of S-SEG.
