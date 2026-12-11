---
type: paper
title: "On the approximation of functions by tanh neural networks"
authors: ["Tim De Ryck", "Samuel Lanthaler", "Siddhartha Mishra"]
year: 2021
venue: "Neural Networks, 143, 732–750"
arxiv: "2104.08938"
doi: 10.1016/j.neunet.2021.08.015
summary: Derives explicit bounds on the error of two-hidden-layer tanh networks in Sobolev norms, for Sobolev-regular, finitely smooth and analytic functions, together with bounds on the widths and the weights.
review: draft
---

## What it shows

- For a function in a Sobolev space on the unit cube, Theorem 5.1 constructs a tanh network with two hidden layers of explicit widths whose error in the supremum norm falls as a power of a size parameter, and whose error in each Sobolev norm falls as the corresponding lower power.
- For an analytic function, Corollary 5.5 gives a two-hidden-layer tanh network of explicit width whose supremum error falls exponentially in the order of smoothness, and a shallow network with the same kind of bound when the analyticity radius is large enough.
- For an analytic function, Corollary 5.6 gives a two-hidden-layer tanh network whose width grows linearly with the size parameter and whose Sobolev error falls at a rate that does not depend on the input dimension.
- The authors note that the results apply to the logistic or sigmoid activation as well, since it is a shifted and scaled hyperbolic tangent.

## Limits

- The weights of the constructed networks can grow very fast with the accuracy, so the bounds are upper bounds for setting the network size rather than a description of trained networks.
- The bounds suffer from the curse of dimensionality: the constants can grow exponentially with the input dimension, although Corollary 5.6 gives a rate that does not depend on the dimension for analytic functions.
- The paper is an approximation result about constructed networks; it says nothing about which functions training finds.
