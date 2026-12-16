---
type: paper
title: "Heavy-Ball Momentum Method in Continuous Time and Discretization Error Analysis"
authors: ["Bochen Lyu", "Xiaojing Zhang", "Fangyi Zheng", "He Wang", "Zheng Wang", "Zhanxing Zhu"]
year: 2025
venue: ""
arxiv: "2506.14806"
summary: Constructs a piecewise-continuous heavy ball flow with discretization error to arbitrary order of the step size and characterizes heavy ball's implicit bias on diagonal linear networks.
review: draft
---

## What it shows

- For the discrete heavy ball update with step size $\eta$ and momentum `\mu`, a piecewise-continuous first-order flow with momentum-filtered gradient `G_k` and counterterms `\gamma_k` matches the iterates to discretization error `O(\eta^\alpha)` for any chosen order `\alpha \ge 1` (Theorem 2.1). The leading `O(\eta^2)` term reproduces the continuous approximation of Ghosh et al. (2023), and the construction recovers the corresponding continuous approximation of gradient descent at `\mu = 0`.
- The `O(\eta^2)` and `O(\eta^3)` expansions imply an implicit gradient regularizer and a directional-smoothness regularizer for heavy ball; the source reports experiments on an MLP where heavy ball has smaller directional smoothness than gradient descent (Figure 1).
- On a two-layer diagonal linear network with squared loss and equal halves at initialization, the limit of the heavy ball flow is the minimizer of a modified hyperbolic-entropy potential subject to interpolation, where the effective scale `\kappa_j(t)` evolves along the trajectory and the potential also has a symmetry-breaking linear term (Theorem 3.1). The source describes the full characterization of the counterterm as an open problem.
- For the `O(\eta^2)` flow, the effective scale is given explicitly in terms of an integral of squared loss gradients and a data-dependent vector (Corollary 3.2); when the integral dominates, the effective scale decreases, so the potential is closer to the $\ell_1$ norm and the limit is sparser.
- In a two-parameter model `f(x; a_1, a_2) = a_1 a_2 x` with squared loss on one example, the source reports that gradient descent, heavy ball, rescaled gradient flow and the heavy ball flow converge to different points on the set of global minima (Figure 2).

## Limits

The continuous approximation is matched to the discrete heavy ball iterates to a controlled order on a finite horizon; it does not by itself prove convergence of the discrete iterates to a particular interpolant. The diagonal-network theorem assumes the limit is an interpolation solution and works with the continuous approximation, not with the discrete iterates directly. The source's experiments on the two-parameter model are numerical and not a theorem that the limits differ. The paper studies deterministic full-batch heavy ball and suggests stochastic and adaptive extensions as future work.
