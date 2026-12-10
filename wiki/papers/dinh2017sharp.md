---
type: paper
title: "Sharp Minima Can Generalize For Deep Nets"
authors: [Laurent Dinh, Razvan Pascanu, Samy Bengio, Yoshua Bengio]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning, PMLR 70:1019-1028"
arxiv: "1703.04933"
doi: 10.48550/arXiv.1703.04933
summary: Shows that for rectified networks a minimum can be made arbitrarily sharp by rescaling its weights without changing the function it computes, so that the sharpness of a minimum is not a property of the function.
review: draft
---

## What it shows

- The notion of flatness of a minimum is relative: three measures are compared, the volume of the region where the loss stays within a tolerance, the eigenvalues of the Hessian, and the maximum loss in a neighbourhood of the minimum ([[Neighborhood loss sharpness (definition)]]).
- For a rectified network the parameters are not identifiable: two parameter vectors that compute the same function can have different curvature. Rescaling the weights of one layer by a factor and of the next by its inverse leaves the function unchanged but multiplies the Hessian by the square of the factor in each block.
- Theorem 4: a one-hidden-layer rectified network at a minimum with a non-zero Hessian has an observationally equivalent parameter whose Hessian has an arbitrarily large spectral norm.
- Theorem 5 extends this to deeper networks: a minimum whose Hessian has a given rank has an observationally equivalent parameter with arbitrarily many large Hessian eigenvalues at once, a count that grows with the rank and shrinks as the smallest layer widens, and is zero when the smallest layer is at least as wide as the rank.
- A rectified-network minimum is observationally equivalent to one with high full-space neighbourhood sharpness, and arbitrarily high only when the parametrization is also allowed to change, so a measure of flatness that ranks minima can be changed by reparametrization alone.

## Limits

- The argument is about the geometry of parameter space and holds for rectified networks with the particular rescaling symmetries it exploits; it does not say that flatness never relates to generalization, only that the sharpness of a minimum is not a property of the function it computes.
- The paper does not measure how a trained solution's generalization changes under reparametrization; it shows that the ranking by sharpness is not invariant.
- The paper's own definition of neighbourhood sharpness is a normalised maximum loss over an Euclidean ball, for a non-negative valued loss and defined up to a constant factor, a modification of the metric of [[keskar2016large]] that it proves its results for.