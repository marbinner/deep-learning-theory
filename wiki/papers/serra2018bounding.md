---
type: paper
title: "Bounding and Counting Linear Regions of Deep Neural Networks"
authors: [Thiago Serra, Christian Tjandraatmadja, Srikumar Ramalingam]
year: 2018
venue: "International Conference on Machine Learning, PMLR 80:4558-4566"
arxiv: "1711.02114"
summary: Gives tighter upper and lower bounds on the maximum number of linear regions of rectifier networks, exact in one input dimension, shows a deep network can have fewer regions than a shallow one, and counts regions by a mixed-integer program.
review: draft
---

## What it shows

- An upper bound on the number of regions of an $L$-layer rectifier network as a sum of products of binomial coefficients over layer widths, which is tight for one hidden layer.
- In one input dimension, the maximum number of regions of a network with $L$ hidden layers is the product of one plus each hidden width, and a construction attains it.
- For input dimension at least $L$ times the hidden width, the maximal number of regions of a deep network with $L$ equal-width layers is strictly less than that of a single-hidden-layer network of total width $Ln$, and the ratio of the two maxima goes to zero as the depth grows.
- Exact enumeration and counting of the regions of a rectifier network by a mixed-integer linear program, on small networks.

## Limits

The upper bound is not known to be tight for more than one hidden layer. The exact counts are computed on small networks; the mixed-integer program maximizes the minimum output of an active neuron, which counts only the non-degenerate cases and so does not double-count the degenerate ones. The results concern the maximum over the parameters, not typical networks.