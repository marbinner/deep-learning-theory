---
type: paper
title: "Revisiting Stochastic Extragradient"
authors: [Konstantin Mishchenko, Dmitry Kovalev, Egor Shulgin, Peter Richtárik, Yura Malitsky]
year: 2020
venue: "Proceedings of the Twenty Third International Conference on Artificial Intelligence and Statistics (AISTATS 2020), PMLR 108:4573-4582"
arxiv: "1905.11373"
summary: Proposes stochastic extragradient that reuses the same sample in both steps, proves convergence bounds for strongly convex and convex regularizers, and argues that the reuse approximates an implicit update.
review: draft
---

## What it shows

- Section 2: reusing the same sample in the extrapolation and update steps makes the stochastic extragradient step approximate the implicit update of the sampled operator; using two different samples does not seem to approximate an implicit update of any operator.
- Theorem 2: for a strongly convex regularizer, almost surely monotone and Lipschitz sampled operators, and bounded variance at the solution, Algorithm 1 with a small enough step size has iterate error bounded by a geometrically decaying term plus a noise floor proportional to the step size and variance.
- Section 4.2 and Figure 2: in the mixture-of-Gaussians experiment, the paper notes that the process is rather unstable and reports that extragradient with the same sample behaved extremely similarly to gradient descent-ascent when the same seed was used for all methods; it also states that conventional independent-sample stochastic extragradient fails on bilinear problems.
- Theorem 4 and Corollary 1: deterministic extragradient on a bilinear game converges linearly for suitable step sizes.

## Limits

- Theorem 2 assumes a strongly convex regularizer and an almost surely monotone Lipschitz sampled operator; Theorem 3 treats convex, not necessarily strongly convex, regularizers and monotone sampled operators with a merit-function bound, so it covers the unregularized monotone bilinear game under pointwise bounded variance. The motivating bilinear game is not strongly monotone.
- The mixture-of-Gaussians experiment compares same-sample and different-sample extragradient and GDA on one example, not a theorem about minibatch sharing across players in an alternating GDA update.
- The guarantee is for the iterate to a neighborhood whose radius depends on the noise at the optimum; it does not claim last-iterate convergence to the exact equilibrium with bounded noise.
