---
type: paper
title: "Optimization Dynamics of Equivariant and Augmented Neural Networks"
authors: ["Oskar Nordenfors", "Fredrik Ohlsson", "Axel Flinth"]
year: 2025
venue: "Transactions on Machine Learning Research (2025)"
arxiv: "2303.13458"
doi:
summary: "Compares training an equivariant network with training an unconstrained one on augmented data: exact augmented training preserves equivariant layers under a condition on the architecture, but these layers can be unstable."
review: draft
---

The first arXiv version is from March 2023, and the text read here is the fifth, from October 2024. The journal and the year of publication are from the record on OpenReview.

## What it shows

- Setting (Sections 2 and 3): a network with linear layers from an affine space of admissible layers and equivariant nonlinearities, a compact group that acts on every layer, and an invariant loss. Three ways of training are compared: the plain risk over all admissible layers, the risk averaged over the group (augmentation) over all admissible layers, and the plain risk over the admissible layers that are equivariant.
- Theorem 3.7, part 2: if the projections onto the admissible and onto the equivariant layers commute, and the layers are parametrized by orthonormal coordinates, gradient flow on the augmented risk keeps equivariant layers equivariant ([[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]]).
- Theorem 3.7, part 1, and Theorem 3.11: augmented and equivariant training have the same stationary points among the equivariant layers. A point that is strictly stable for augmented training is strictly stable for equivariant training, and the converse fails ([[Augmented and equivariant training share their equivariant stationary points but not the stable ones]]).
- Section 4, Figure 4: on MNIST with quarter turns, networks that start with equivariant layers stay at a distance of order $10^{-7}$ from them under augmented gradient descent, settle at a distance of a few thousandths with batches of 25 or 100, and drift far away with batches of one ([[Small batches of augmented data push the layers of a network off the equivariant set]]).
- Appendix E.2, Figure 7: fully connected networks with the cross-entropy loss and four groups. From a random start among the equivariant layers, gradient descent over the whole augmented training set moves slowly away from them in every one of the four cases, though much less than plain training does. So the equivariant layers are preserved, but they do not attract.

## Limits

- The theorems are about gradient flow on the exact average over the group, and extend to gradient descent. The source leaves stochastic gradient descent out: "The extension to SGD is more complicated, and deemed outside the scope of this work" (Remark 3.8).
- They speak only of points where the layers are already equivariant. They do not say whether training that starts elsewhere approaches these points.
- The condition on the architecture fails for some choices, such as convolutional filters whose support is not symmetric (Example 3.6 and Appendix B).
- The experiment uses one small convolutional network, one group and one learning rate for the augmented phase. The second experiment has more groups, and it uses full gradient descent only.
