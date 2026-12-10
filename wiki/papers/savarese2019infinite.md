---
type: paper
title: "How do infinite width bounded norm networks look in function space?"
authors: [Pedro Savarese, Itay Evron, Daniel Soudry, Nathan Srebro]
year: 2019
venue: "Proceedings of the Thirty-Second Conference on Learning Theory (PMLR 99:2667-2690)"
arxiv: "1902.05040"
summary: Defines the representation cost of a function as the smallest weight norm of an infinite-width ReLU network that realizes it, and computes it exactly for univariate functions.
review: draft
---

## What it shows

- Defines the cost of a two-layer ReLU network as half the squared Euclidean norm of its non-bias weights, and the representation cost of a function as the smallest such cost over the networks that compute it; the extended cost is the limit of that smallest cost over networks that approximate the function in the supremum norm (Section 2, Eqs. (3)–(6)).
- For every function from the real line to the reals, the extended representation cost equals the larger of two quantities: the integral of the absolute value of the second derivative — the total variation of the derivative — and the absolute value of the sum of the derivative's limits at the two ends of the line (Theorem 3.1).
- Minimizing a loss plus a weight-decay penalty over the parameters of a two-layer ReLU network is therefore equivalent to minimizing the same loss plus that penalty on the representation cost, over univariate functions (Corollary 3.2).
- Among the functions that interpolate a finite set of points in one dimension, a linear spline interpolation has the least representation cost (Theorem 3.3).
- For a parallel architecture of independent deep ReLU subnetworks without biases, the same argument turns squared-norm control on all layers into a bridge penalty of exponent two over the depth on the last-layer weights (Appendix C, Theorem C.1).

## Limits

The exact function-space description is one-dimensional. The paper states that a naive generalization to higher dimensions — the integral of the nuclear norm of the Hessian — cannot be right, and gives a function with vanishing Hessian integral but positive representation cost (Claim 5.2), leaving the multivariate case open. Its depth result is for a parallel architecture, not a fully connected deep network, and the paper says it does not know whether depth changes the bias for fully connected deep ReLU networks (Section 6). The equivalence of weight decay and a function-space penalty is proved for univariate functions; in the multivariate case the paper states the equivalence of the two minimization problems as its motivation (Section 2, Eqs. (10)–(11)). The paper appeared at COLT 2019 (PMLR 99:2667-2690); the text read is the arXiv version, 1902.05040.