---
type: paper
title: "Revisiting Gradient Clipping: Stochastic bias and tight convergence guarantees"
authors: ["Anastasia Koloskova", "Hadrien Hendrikx", "Sebastian U. Stich"]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning, PMLR 202:17343-17363"
arxiv: "2305.01588"
summary: Gives convergence guarantees for clipped gradient methods at any clipping threshold, showing that clipping changes only higher-order terms with exact gradients but imposes an unavoidable bias with stochastic ones.
review: draft
---

## What it shows

- Defines clipped stochastic gradient descent at a clipping radius `c` and a step size `η`, with the clipping operator that scales a vector down to length `c` when its norm exceeds `c` and leaves it unchanged otherwise (Section 1, Eqs. (2) and (3)).
- States a local `(L_0,L_1)`-smoothness condition, in which the gradient changes by at most `(L_0 + L_1` times its norm at the point`)` times the distance, over distances at most `1/L_1`, and uses it throughout (Assumption 1.2).
- Proves that clipped gradient descent with exact gradients and step size at most `1/[9(L_0+cL_1)]` reaches an average gradient norm of order the square root of the initial objective gap over the number of steps, plus the gap over the number of steps times the threshold; the clipping threshold therefore affects only a term of order one over the number of steps and not the leading term (Theorem 2.1).
- Proves the analogue for convex and strongly convex objectives, where the initial clipped phase slows the forgetting of the initial condition but not the leading term (Theorems 2.3 and 2.5).
- Proves that clipped stochastic gradient descent with only a bounded variance reaches a neighbourhood whose radius is of order the smaller of the noise scale and the noise scale squared over the threshold, plus the usual terms (Theorem 3.3).
- Proves matching lower bounds: for any threshold at most twice the noise scale there are objectives with variance at most that scale whose clipped-SGD fixed points have gradient norm at least a constant times the noise scale, and others with gradient norm at least the noise scale squared over a constant times the threshold, so clipping cannot converge to the exact critical point under bounded variance (Theorems 3.1 and 3.2).
- Reports experiments on logistic regression on w1a and on a quadratic objective with chi-squared noise, confirming that a smaller clipping radius allows larger step sizes and that the stochastic bias persists (Section 4 and Figures 1 and 2).

## Limits

- The deterministic guarantees are for exact gradients; they say nothing about the stochastic gradients that training uses, where the paper proves a bias instead.
- The upper bound requires a step size at most `1/[9(L_0+cL_1)]`, which depends on the unknown constants `L_0` and `L_1` and on the chosen threshold, so it is not a guarantee for an arbitrary step size.
- The stochastic lower bounds are worst-case constructions within the class of functions with bounded variance and local `(L_0,L_1)`-smoothness; they show that no threshold gives exact convergence in that class, not that every instance fails to converge.
- The experiments are on a logistic regression problem and a synthetic quadratic objective; they do not test deep networks.
