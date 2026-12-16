---
type: paper
title: "Wide Neural Networks Trained with Weight Decay Provably Exhibit Neural Collapse"
authors: [Arthur Jacot, Peter Súkeník, Zihan Wang, Marco Mondelli]
year: 2024
venue: "ICLR 2025"
arxiv: "2410.04887"
summary: Proves within-class variability collapse in end-to-end gradient descent training with weight decay for wide pyramidal networks with at least two linear layers, and gives conditions for the other neural-collapse properties.
review: draft
---

## What it shows

- Theorem 3.1 and the paragraph before it: a network ending with at least two linear layers, whose last-layer output approximately interpolates one-hot labels, whose linear-head weights are approximately balanced, and whose last-layer representations and linear-head weights are bounded, has within-class variability bounded by a quantity that vanishes as the interpolation error and the imbalance between consecutive linear-layer Gram matrices vanish. If the linear head is also well conditioned, bounds on the conditioning of the last weight matrix and of the class means give orthogonality of class means (NC2) and alignment of class means with the last weight matrix (NC3).
- Theorem 4.4: for a network with one wide first layer followed by a pyramidal topology, a smooth activation satisfying Assumption 4.2, and an initialization satisfying the singular-value condition of Assumption 4.3, sufficiently small weight decay and learning rate and sufficiently many steps of gradient descent on the $\ell_2$-regularized squared loss make within-class variability vanish.
- Theorem 5.2: when the nonlinear part can fit the labels with finite parameter norm and the weight decay is small enough, every global minimizer of the regularized squared loss has a well-conditioned linear head and its last weight matrix is controlled by the number of nonlinear layers, which yields bounds on NC1, NC2 and NC3. Proposition 5.3 gives a related conditional bound on a linear layer from a bounded neural tangent kernel, approximate interpolation and bounded weights.
- Experiments on MLP and ResNet20 models with deep linear heads on MNIST and CIFAR10 report that NC2 improves as the linear head gets deeper and that the linear layers become increasingly balanced during training.

## Limits

The end-to-end gradient-descent theorem covers networks that end with two or more linear layers, have a wide first layer with non-increasing widths above it, and use a smooth activation satisfying Assumption 4.2; it does not cover ReLU networks, minimum over-parameterization, or architectures with a single linear classifier layer. The statements use one-hot labels; the balance in Theorem 3.1 is balancedness of the linear layers, not balance of class sizes. NC2 and NC3 are proved along gradient descent only under additional conditions (global optimality or stability at large learning rates); the gradient-descent theorem itself proves only NC1. The paper leaves extensions to minimal over-parameterization and ReLU networks as expected but unproved.
