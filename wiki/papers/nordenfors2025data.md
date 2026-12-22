---
type: paper
title: "Data Augmentation and Regularization for Learning Group Equivariance"
authors: [Oskar Nordenfors, Axel Flinth]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.06547"
summary: "Proves that a large enough penalty on the part of the weights that is not equivariant makes training on augmented data converge to equivariant networks."
review: draft
---

## What it shows

- Theorem 3: for the gradient flow of the augmented risk with a penalty on the part of the weights across the set of equivariant weights, and for every distance at the start, a strong enough penalty makes the weights converge to the set exponentially fast. The proof bounds the rate of change of the squared distance to the set (equation 3).
- Remark 2: near a strict local minimum of training with equivariant weights, a strong enough penalty makes the second derivative positive definite, so that nearby starts converge to that point.
- Section IV: small convolutional networks on images that are rotated by multiples of 90 degrees, trained by SGD on MNIST. With a strong penalty the network trained on augmented data stays close to the set. With the weakest penalty it drifts away.

## Limits

- Theorem 3 assumes that the second derivative of the augmented risk across the set is bounded below on the whole set and that the third derivative is bounded everywhere.
- The penalty acts only on the part of the weights across the set, not on all weights as weight decay does.
