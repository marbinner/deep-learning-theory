---
type: paper
title: "The power of depth for feedforward neural networks"
authors: [Ronen Eldan, Ohad Shamir]
year: 2016
venue: 29th Annual Conference on Learning Theory, PMLR 49:907–940
arxiv: "1512.03965"
url: https://proceedings.mlr.press/v49/eldan16.html
summary: Shows that a three-layer network of polynomial width computes a function that no two-layer network approximates to constant accuracy in high dimension unless its width is exponential in the dimension.
review: draft
---

## What it shows

- A separation between three and two layers: for every large enough dimension $d$ there is a probability measure and a function $f^\star$, bounded and supported in a ball of radius of order the square root of $d$, expressible by a three-layer network of width of order $d^{19/4}$, such that every two-layer network of width at most exponential in $d$ has squared error at least a constant under that measure (Theorem 1).
- The result needs only two conditions on the activation: that its two-layer networks approximate every Lipschitz univariate function with a number of units of order the inverse accuracy, and that it grows at most polynomially (Assumptions 1 and 2). It therefore covers ReLU, sigmoid and threshold activations.
- The proof technique: the Fourier transform of a two-layer network times a smooth density is supported on a union of tubes through the origin, one per first-layer direction, and in high dimension such a union covers an exponentially small part of a large sphere, while the constructed target has mass at high frequencies (Section 2).
- The target is approximately radial, and a three-layer network computes it by first approximating the squared norm and then a univariate function of it (Section 2 and Proposition 2).

## Limits

The separation is asymptotic in the dimension, and the constants are not explicit. The target is constructed to make the lower bound work; the paper conjectures, but does not prove, that a much wider family of radial functions has the same property (Section 1). It is a statement about representation, not about training.
