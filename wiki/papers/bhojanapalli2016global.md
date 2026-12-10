---
type: paper
title: "Global Optimality of Local Search for Low Rank Matrix Recovery"
authors: [Srinadh Bhojanapalli, Behnam Neyshabur, Nathan Srebro]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1605.07221"
summary: Proves that the factorized objective of low-rank matrix sensing has no spurious local minima under a restricted isometry property, and that every non-global critical point is a strict saddle.
review: draft
---

## What it shows

- For the factorized matrix sensing objective, the squared error between the measurements and the factorized matrix, with a positive semidefinite target of rank at most the number of columns of the factor, proves that every local minimum is a global minimum when the measurement operator satisfies the restricted isometry property of order twice that rank with a constant below one fifth and the measurements are noiseless (Theorem 4.1, Section 4).
- With noisy measurements and a constant below one tenth, proves that every local minimum is within a distance of the target that shrinks as the number of measurements grows, with probability at least one minus ten over the square of the side (Theorem 3.1, Section 3).
- Proves that every first-order critical point that is not a global minimum has a Hessian with a negative eigenvalue bounded away from zero, so that every such point is a strict saddle (Theorem 3.2, Section 3).
- Combines the two with the convergence result of Ge et al. for perturbed stochastic gradient descent to obtain a polynomial-time convergence guarantee from a random initialization (Theorem 3.3, Section 3).
- Gives explicit examples of measurement operators, outside the restricted isometry property, for which the factorized objective has a non-global local minimum, and argues that the problem is NP-hard in general (Section 5).

## Limits

The theorem is about the loss surface and the restricted isometry property; it does not claim that every measurement operator gives a benign landscape, and Section 5 constructs operators that do not. The result is for a positive semidefinite target, which the paper states as a standing assumption. The convergence guarantee is for a perturbed stochastic gradient descent with a projection onto a ball, not for plain gradient descent.
