---
type: paper
summary: "Introduces the SELU activation and proves that, with it, the mean and the variance of a layer's activations map to a fixed point across many layers."
title: "Self-Normalizing Neural Networks"
authors: ["Günter Klambauer", "Thomas Unterthiner", "Andreas Mayr", "Sepp Hochreiter"]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.02515"
review: draft
---

This paper introduces the **scaled exponential linear unit** (SELU) and the *self-normalizing feed-forward
network*: a network in which the mean and the variance of the activations of one layer are mapped, by the
activation together with the weight moments of its units, to a fixed point near zero mean and unit variance
in the layer above. With SELU units, the layer-to-layer map of the two moments has the stable fixed point
exactly at zero mean and unit variance when a unit's two weight moments are $0$ and $1$, and a stable and
attracting fixed point that depends on them and lies near $(0,1)$ otherwise; both are proved with the
Banach fixed-point theorem. For activations whose variance lies far from that point the paper bounds the
variance from above and from below, so that neither exploding nor vanishing gradients are possible. The experiments are on
121 UCI tasks, drug-discovery benchmarks and astronomy tasks, against feed-forward networks with batch
normalization, layer normalization, weight normalization, highway and residual connections.