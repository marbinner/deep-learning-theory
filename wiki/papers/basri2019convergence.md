---
type: paper
title: "The Convergence Rate of Neural Networks for Learned Functions of Different Frequencies"
authors: [Ronen Basri, David Jacobs, Yoni Kasten, Shira Kritchman]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1906.00425"
summary: Computes the eigenvalues of the linearized two-layer network on the unit sphere, predicts that convergence time grows as a power of the frequency, and shows that a network without bias cannot represent odd frequencies above one.
review: draft
---

## What it shows

- Reviews a linear dynamics model for a two-layer ReLU network with a fixed second layer, normalized inputs and gradient descent on the squared loss; the training error decomposes along the eigenvectors of the expected Gram matrix.
- Shows that when the training data are uniform on the sphere, this matrix is a convolution and its eigenvectors are spherical harmonics.
- Computes the eigenvalues without bias and with bias. Without bias the odd frequencies above one vanish from the spectrum, so the network cannot represent them; with bias all frequencies are present.
- Predicts convergence times from the eigenvalues: on the circle the time grows as the square of the frequency, on the two-sphere as about the cube, and in higher dimensions as a power that grows with the dimension. Experiments with shallow and deep networks follow these powers.

## Limits

The analysis assumes a heavily overparameterized two-layer network whose dynamics stay in the linear regime, with fixed second layer in the main model. The predictions for deep networks are experimental. Relevance of the lazy-training analysis to large-scale systems is left open.