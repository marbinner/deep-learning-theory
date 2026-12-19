---
type: paper
title: "Gradient-based Hyperparameter Optimization through Reversible Learning."
authors: ["Dougal Maclaurin", "David Duvenaud", "Ryan P. Adams"]
year: 2015
venue: "Proceedings of the 32nd International Conference on Machine Learning (ICML 2015), PMLR 37:2113–2122"
arxiv: "1502.03492"
summary: Exact hypergradients of the validation loss with respect to all continuous hyperparameters, computed by exactly reversing stochastic gradient descent with momentum, optimize schedules and initializations.
review: draft
---

## What it shows

- Computes the gradient of the validation loss with respect to all hyperparameters by chaining derivatives backwards through the entire training procedure: reverse-mode differentiation applied to the sequence of training updates, so that the hypergradient is exact for the training run that was executed (Sections 1 and 2).
- Shows that stochastic gradient descent with momentum is reversible with exact arithmetic, giving an algorithm that runs the updates backwards interleaved with gradient computations and outputs the gradient of a function of the trained weights with respect to the initial weights, the learning-rate and momentum schedules and any other hyperparameters affecting the training gradients (Section 2.1, Algorithms 1–2).
- Notes that the Hessian-vector products the reverse pass needs can be computed exactly by applying reverse-mode differentiation to the gradient dotted with a vector (Pearlmutter 1994), so the time complexity of the reverse pass is linear in the number of training steps, the same as forward SGD (Section 2.1).
- Reports that with finite precision the reversal is not exact and introduces auxiliary bits to handle the arithmetic; with momentum 0.9 the method reduces the memory requirements of reverse-mode differentiation of hyperparameters by a factor of 200 (Sections 1.1 and 2.1).
- Optimizes thousands of hyperparameters — fine-grained learning-rate and momentum schedules, per-layer initialization distributions, per-input regularization schemes — on neural networks, and examines the optimized schedules against standard advice (Sections 1.1 and 3).

## Limits

- The hypergradient is exact for the executed trajectory, not for the idealized optimization: the paper's theory of exact reversibility assumes exact arithmetic, and finite-precision runs need the auxiliary-bit mechanism.
- The method requires the whole training procedure to be stored or reproducible, so its memory and compute scale with the number of training steps; the paper's contribution is to make this feasible, not to remove it.
- No convergence guarantee for hyperparameter optimization with these gradients is stated; the results are empirical.