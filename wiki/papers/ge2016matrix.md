---
type: paper
title: "Matrix Completion has No Spurious Local Minimum"
authors: [Rong Ge, Jason D. Lee, Tengyu Ma]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1605.07272"
summary: Proves that the regularized factorized objective of positive semidefinite matrix completion has no spurious local minimum when entries are observed independently at random.
review: draft
---

## What it shows

- For positive semidefinite matrix completion with each entry observed independently with a fixed probability, proves that every local minimum of a regularized objective, the squared error on the observed entries plus a penalty on large rows of the factor, recovers the target exactly, when that probability is at least a polynomial in the incoherence and condition-number parameters divided by the dimension (Theorem 1.1 and its precise form Theorem 5.3, Sections 1.1 and 5).
- Proves the corresponding approximate statement for a point that satisfies the first-order condition and a relaxed second-order condition, so that the geometry also supports algorithms that stop at approximate critical points (Theorem 5.3, Section 5).
- Extends the conclusion to noisy observations, where every local minimum is close to the target rather than equal to it (Appendix B).
- Uses the result to argue that stochastic gradient descent from an arbitrary starting point, and gradient descent from a random one, reach the target in polynomial time (Theorem 1.2, Section 1.1).

## Limits

The result is for positive semidefinite targets and for entries observed independently at random; it does not cover an arbitrary deterministic pattern of observations. The objective carries a specific penalty on the rows of the factor, which the paper introduces so that the analysis can rule out coherent local minima. The theorem is about the objective, not about a particular training run; the algorithmic conclusion is drawn from separate results on perturbed gradient methods.
