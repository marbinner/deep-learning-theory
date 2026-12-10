---
type: paper
title: "On the Generalization of Equivariance and Convolution in Neural Networks to the Action of Compact Groups"
authors: ["Risi Kondor", "Shubhendu Trivedi"]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML)"
arxiv: "1802.03690"
summary: Defines convolution of functions on the quotient spaces of a compact group and proves that a feed-forward network is equivariant to the group action if and only if each of its linear layers is such a convolution.
review: draft
---

## What it shows

- Defines an equivariant feed-forward network: a network whose activations transform by the action of the group whenever its input does (Definition 3).
- Defines convolution of functions on the quotient spaces of a compact group, and the convolutional network whose linear layers are such convolutions (Definitions 4 and 5).
- Proves that a feed-forward network whose layers are indexed by quotient spaces of a compact group is equivariant to the action of the group if and only if it is a group convolutional network (Theorem 1). The forward direction is an elementary computation; the converse is proved in Appendix E.
- Gives rotation-equivariant networks, spherical CNNs and message passing networks as instances (Section 6).

## Limits

- The theorem is about a network whose index sets are quotient spaces of one compact group, with one group acting on every layer; it does not cover a product of symmetries acting differently on different layers.
- The proof of the converse direction assumes the layers are linear maps followed by pointwise nonlinearities, as in the paper's Definition 1.
- The paper states the result for compact groups; the plane $\mathbb{R}^2$ behind an ordinary convolutional network is not compact, and the paper says its analysis extends to it with small modifications, because it is one of a handful of families of exceptional non-compact groups.
