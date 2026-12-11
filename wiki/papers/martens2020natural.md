---
type: paper
title: "New Insights and Perspectives on the Natural Gradient Method"
authors: [James Martens]
year: 2019
venue: "Journal of Machine Learning Research, 21(146):1-76 (2020)"
arxiv: "1412.1193"
url: "https://jmlr.org/papers/v21/17-678.html"
summary: A critical analysis of natural gradient descent as steepest descent under the Kullback-Leibler divergence, with the Fisher information matrix as the generalized Gauss-Newton matrix.
review: draft
---

## What it shows

- Derives the natural gradient as the steepest descent direction for an objective under a constraint on the Kullback-Leibler divergence from the current model, from the Taylor expansion of the divergence to second order and the characterization of steepest descent under a quadratic constraint (Section 6).
- Defines the Fisher information matrix as the expected outer product of the score, notes that it is positive semi-definite and the negative expected Hessian of the log density, and gives its forms for a conditional model with the population and the empirical input distribution (Section 5).
- Shows that the Fisher and the generalized Gauss-Newton matrix are equal when the loss is the negative log-density of an exponential family whose natural parameter is the network output, and that the equality is equivalent to the expected Hessian of the log density being that Hessian itself (Section 9.2).
- Proves that a curvature matrix that is an expectation of a Jacobian transpose times a matrix times the Jacobian transforms as the metric does under a smooth invertible reparameterization, that the Fisher is of this form, and that the Hessian is not; from this it shows that the path of the idealized natural gradient with infinitesimal steps is invariant, and that a finite step is only approximately invariant, with an error of order the square of the step size (Section 12, Theorem 1 and Corollary 2).
- Distinguishes the Fisher from the empirical Fisher, gives a one-parameter quadratic on which a method preconditioned by the empirical Fisher fails to converge at a linear rate while the exact Fisher converges, and reviews the diagonal methods built on the empirical Fisher (Section 11).
- Reviews Amari's Fisher-efficiency result, that the natural gradient with a step size decaying as the inverse of the iteration attains the Cramér-Rao variance bound asymptotically, and lists its conditions: convergence to a global optimum, the Fisher computed on the full training distribution, and realizability (Section 14.1).
- Derives bounds on the expected objective of a stochastic second-order method on a convex quadratic, for a constant step size and for a decaying one, and analyses Polyak averaging in the same setting (Theorems 3, 5 and 6, Section 14).

## Limits

- It is a review and a set of analyses, not an empirical study: it reports no training experiment on a deep network of its own.
- The equivalence of the Fisher and the generalized Gauss-Newton matrix holds under the exponential-family condition and depends on how the loss and the network are separated; the paper says the choice matters for the Gauss-Newton matrix and not for the Fisher (Section 9.2).
- The invariance is exact only for infinitesimal steps; the paper says a practical method with finite steps is only approximately invariant (Section 12).
- The convergence theorems are for a convex quadratic objective, a fixed curvature matrix and a gradient noise of constant covariance, and the paper says the asymptotic Fisher-efficiency result does not explain the pre-asymptotic behaviour (Section 14).
- The paper says that why second-order methods based on the Fisher or the generalized Gauss-Newton matrix work better than Hessian-based ones in network training is an open question (Section 15).
