---
type: paper
title: "Characterizing Implicit Bias in Terms of Optimization Geometry"
authors: [Suriya Gunasekar, Jason Lee, Daniel Soudry, Nathan Srebro]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML 2018), PMLR 80:1832-1841"
arxiv: "1802.08246"
summary: Characterizes the implicit bias of mirror descent, natural gradient descent, steepest descent in any norm and AdaGrad on underdetermined linear models.
review: draft
---

## What it shows

- For losses with a unique finite root, such as the squared loss, on a realizable dataset, mirror descent with respect to a strongly convex potential converges to the global minimum with smallest Bregman divergence to the initialization (Theorem 1), independently of the step-size sequence; with dual momentum and the initialization at the minimizer of the potential the same holds (Theorem 1b).
- The characterization breaks for mirror descent with primal momentum (Example 3, Proposition 3a), for natural gradient descent with a finite first step (Example 4, Proposition 4a), and for steepest descent with respect to a general norm even in the infinitesimal step-size limit (Example 5): the limit point then depends on the step size.
- For strictly monotone losses with an exponential tail, such as the exponential loss, on separable data, steepest descent with respect to any norm converges in direction to the maximum-margin separator of the unit ball of that norm, for all initializations and all bounded step sizes below an explicit bound (Theorem 6); coordinate descent is the special case of the $\ell_1$ norm.
- AdaGrad on the exponential loss does not have such a robust characterization: its preconditioning matrix has bounded entries, so the limit direction depends on the initialization, the initial preconditioner and the step size (Theorem 7).
- For a symmetric matrix factorization written as a product of two factors, trained with the exponential loss on data separable by a positive semidefinite classifier, the limit direction of a factor is a first-order stationary point of the problem of minimizing its squared spectral norm subject to unit margins (Theorem 8), under the conditions that the updates and the gradients converge in direction; any global minimum of that problem gives a predictor of minimum nuclear norm (Remark after Theorem 8).

## Limits

The characterizations are for linear models with one output: least squares or separable classification with a linear predictor, and a matrix factorization of a linear predictor. The paper states that extending them to nonlinear networks is future work. Theorem 8 needs the updates and the gradients to converge in direction, which the paper does not prove; it concludes only that the limit direction is a first-order stationary point of the margin problem, not that it is its global minimum. The results for steepest descent with general norms need a step-size bound; coordinate descent with exact line search can take infinite steps and converge in a different direction.