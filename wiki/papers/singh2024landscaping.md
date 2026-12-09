---
type: paper
title: "Landscaping Linear Mode Connectivity"
authors: [Sidak Pal Singh, Linara Adilova, Michael Kamp, Asja Fischer, Bernhard Schölkopf, Thomas Hofmann]
year: 2024
venue: "ICML 2024 Workshop on High-dimensional Learning Dynamics (HiLD)"
arxiv: "2406.16300"
summary: Gives a second-order expansion of the loss barrier between two final child networks forked from a common point and checks it against measured barriers, with a mountainside-and-ridge picture of where barriers come from.
review: draft
---

## What it shows

- Observes that when sibling networks are forked from initialization a wide ridge separates them throughout training, that forking a few epochs in leaves a lower ridge that extends to convergence, and that forking much later leaves essentially a bump (Section 2).
- Derives, in Proposition 1, that the loss barrier curve of the linear interpolation between two final child networks is, to second order in their parameter difference, the quadratic form of the convex combination of the two Hessians at the endpoints, with a cubic remainder; the same holds layer by layer in Proposition 2.
- Reports that the predicted barriers fall in the right ballpark of the measured ones for ResNet-20 on CIFAR-10 forked at different epochs, and that the layer-wise predictions match the layer-wise barriers of Adilova et al. (2023) on ResNet-18 (Section 3 and Appendix B).
- Builds a one-dimensional toy model of two minima whose product of quadratic approximations has a barrier between them, to illustrate how a hierarchy of barriers could arise (Section 4).

## Limits

The paper is a workshop paper. Proposition 1 is an expansion with an explicit remainder, not a bound, and its check against measured barriers is on one architecture, ResNet-20 on CIFAR-10 forked at different epochs; the layerwise check of Proposition 2 is on ResNet-18. The mountainside-and-ridge perspective is presented as a hypothesis and a metaphor, and the questions of whether an early geometric indicator predicts the final barrier and of going beyond the second-order model are left open.
