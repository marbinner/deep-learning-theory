---
type: paper
title: "Deep Learning without Poor Local Minima"
authors: [Kenji Kawaguchi]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1605.07110"
summary: Proves for deep linear networks trained on the squared loss that every local minimum is global and every other critical point is a saddle.
review: draft
---

## What it shows

- For a deep linear network of any depth and any layer widths, with the squared-error loss and training data whose input Gram matrix and input-output cross-covariance have full rank and whose target covariance has distinct eigenvalues, proves that the loss is non-convex and non-concave, every local minimum is a global minimum, and every critical point that is not a global minimum is a saddle point (Theorem 2.3, Section 2.3).
- Shows that for a network deeper than three layers there are saddle points whose Hessian has no negative eigenvalue, while for a three-layer network every saddle has a negative eigenvalue (Corollary 2.4).
- Reduces a deep nonlinear ReLU network to the deep linear model under the assumptions that the activation patterns are Bernoulli variables with a common probability and that they are independent of the inputs and the weights, and obtains the same four statements for the expected squared loss (Corollary 3.2, Section 3.3).
- Proves the 1989 conjecture of Baldi and Hornik that every local minimum of a deep linear network is global, with weaker conditions than the conjecture assumed (Section 2.2 and Appendix D).

## Limits

The theorem is about the loss surface and not about an algorithm: it does not say that gradient descent reaches a global minimum, and it does not bound the time to escape a saddle. The assumptions on the data are that the input Gram matrix and the input-output cross-covariance have full rank, that $d_y \le d_x$, and that the target covariance matrix has distinct eigenvalues. The nonlinear statement is for the expected loss after averaging over independent random activation patterns, which is a reduction to the linear model rather than a statement about a trained nonlinear network.