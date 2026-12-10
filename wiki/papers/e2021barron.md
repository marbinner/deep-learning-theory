---
type: paper
title: "The Barron Space and the Flow-Induced Function Spaces for Neural Network Models"
authors: [Weinan E, Chao Ma, Lei Wu]
year: 2021
venue: Constructive Approximation 55(1), 369–406
arxiv: "1906.08039"
doi: 10.1007/s00365-021-09549-y
summary: Defines the Barron space of functions represented by two-layer networks in the infinite-width limit, proves dimension-free approximation theorems for it, and builds the analogous spaces for residual networks.
review: draft
---

## What it shows

- Defines the Barron norm of a function as the smallest cost of a probability distribution over the parameters of a single ReLU unit that represents the function as an infinite-width two-layer network (Section 2.1).
- A direct approximation theorem: every function with finite Barron norm is approximated by a two-layer ReLU network of $m$ units with squared $L_2$ error at most three times the squared Barron norm over $m$, with a path norm of the weights at most twice the Barron norm, and with constants that do not depend on the input dimension (Theorem 4).
- An inverse approximation theorem: a continuous function that is a pointwise limit of two-layer networks whose path norm is bounded by a constant lies in the Barron space with norm at most that constant (Theorem 5).
- A bound on the Rademacher complexity of a ball in the Barron space, of order the radius times the square root of the dimension's logarithm divided by the sample size, from which the paper concludes that Barron functions are learnable efficiently (Theorem 6).

The theorem numbers in this note follow the arXiv text of the paper (Theorems 4, 5 and 6 above are the direct, inverse and Rademacher theorems of arXiv:1906.08039). The published version numbers the same theorems differently: direct is Theorem 1, inverse Theorem 2 and Rademacher Theorem 3 there, and the flow-induced theorems of Section 3 (Theorems 11, 12 and 13 on arXiv) are Theorems 6, 7 and 8 in the published text (Springer, doi:10.1007/s00365-021-09549-y).

## Limits

The approximation error of Theorem 4 is measured in $L_2$ with respect to a probability distribution on the domain that the paper leaves unspecified, not uniformly. The constants do not depend on the dimension, but the Barron norm of a target may grow with it. The paper states that the norm it defines differs from the spectral norm of Barron's original papers (Remark 1), and it uses "space" and "norm" loosely, without checking that the flow-induced quantities are norms (Section 1).
