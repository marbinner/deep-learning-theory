---
type: paper
title: "Convergence of Adam Under Relaxed Assumptions"
authors: [Haochuan Li, Alexander Rakhlin, Ali Jadbabaie]
year: 2023
venue: "arXiv preprint"
arxiv: "2304.13972"
summary: "Proves that Adam reaches an approximate stationary point of a non-convex stochastic objective under a smoothness condition that bounds the local smoothness by a sub-quadratic function of the gradient norm, at a dimension-free rate."
review: draft
---

## What it shows

- Proves that Adam, with suitable choices of its first-moment decay rate, its second-moment decay rate and its step size, reaches an average squared gradient norm below any given accuracy with probability at least one minus any given failure probability, under three conditions: the objective differentiable, closed and bounded below; the local smoothness bounded by a constant plus a constant times the gradient norm raised to a power below two; the gradient noise centered and either almost surely bounded or sub-Gaussian (Theorems 4.1 and 4.2).
- Bounds the gradients along the Adam trajectory by a constant that depends on the initial sub-optimality gap and the smoothness constants but not on the accuracy sought; the gradient complexity is of order the fourth power of the inverse accuracy and does not depend on the dimension (Sections 1 and 4).
- Proposes a variance-reduced version of Adam with an accelerated gradient complexity of order the cube of the inverse accuracy (Section 1).

## Limits

- The result is for a non-convex stochastic objective, and what it bounds is the average squared gradient norm, not the distance to a minimizer and not the direction of the iterates.
- The gradient noise is assumed almost surely bounded or sub-Gaussian with a known scale; the paper leaves the standard bounded-variance assumption as future work (Section 3.2.2).
- The step size and the first-moment decay rate must be chosen of order the square of the accuracy, and the rate depends explicitly on the constant in the denominator of Adam, unlike earlier analyses that depend polynomially on the dimension instead.
- The paper is an arXiv preprint (35 pages in its latest version), not a published venue.