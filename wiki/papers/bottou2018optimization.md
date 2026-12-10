---
type: paper
title: "Optimization Methods for Large-Scale Machine Learning"
authors: [Léon Bottou, Frank E. Curtis, Jorge Nocedal]
year: 2018
venue: "SIAM Review, 60(2):223-311"
arxiv: "1606.04838"
doi: 10.1137/16M1080173
summary: A review of optimization for large-scale machine learning that covers stochastic gradient methods, noise reduction, and second-order methods including Newton, quasi-Newton, Gauss-Newton and natural gradient.
review: draft
---

## What it shows

- States that on a strongly convex quadratic, a full gradient step after the linear change of variables with the inverse square root of the Hessian, at step size one, reaches the minimizer in a single iteration, which is one iteration of Newton's method (Section 6, Equation (6.2) and the paragraph after it).
- Describes Hessian-free inexact Newton methods that solve the Newton system with conjugate gradient using Hessian-vector products, and subsampled variants for large samples (Section 6.1).
- Describes quasi-Newton methods, chiefly BFGS and L-BFGS, and their stochastic extensions (Section 6.2).
- Describes Gauss-Newton methods, which replace the Hessian by a second-moment matrix of the model Jacobian, and their generalized form for a convex loss (Section 6.3).
- Derives the natural gradient from the Kullback–Leibler divergence and the Fisher information matrix, giving the update in which the gradient is premultiplied by the inverse Fisher matrix (Section 6.4, Equations (6.19)–(6.24)).
- Notes that the Fisher and the Hessian involve expectations over different distributions, so they do not coincide in general, but that when the model distribution approaches the true one the Fisher approaches the Hessian and the natural gradient and Newton's method behave similarly near the optimum (Section 6.4).
- Describes diagonal scalings, including a running estimate of the diagonal of the Gauss–Newton matrix, RMSprop and Adagrad (Section 6.5).

## Limits

- It is a review: the results it states are drawn from the papers it cites, and it does not prove new convergence theorems for second-order methods.
- The comparison between the natural gradient and Newton's method near the optimum is stated in prose, as an argument about the two expectations, and not as a theorem with a rate.
- The one-step convergence of Newton's method is stated for a strongly convex quadratic with a positive-definite Hessian; it is not a statement about a non-quadratic loss or a stochastic method.
