---
type: paper
title: "On Lazy Training in Differentiable Programming"
authors: ["Lénaïc Chizat", "Edouard Oyallon", "Francis Bach"]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1812.07956"
summary: Shows that lazy training, in which a model behaves as its linearization at initialization, follows from the scale of the model rather than from over-parameterization, and that convolutional networks lose accuracy in that regime.
review: draft
---

## What it shows

- A model is in the lazy regime when its differential changes little while the loss falls. The paper measures this by an inverse relative scale at initialization, which for a model whose output is multiplied by a scale decreases as the inverse scale (Section 1.2).
- Theorems 2.2 and 2.4 bound the distance of the gradient flow of the scaled objective from that of its linearization: for a large scale the two paths stay close on any fixed time horizon (Theorem 2.2) and, under a strongly convex loss, uniformly in time (Theorem 2.4), and with a strongly convex loss the lazy flow converges linearly, to the global minimizer when the differential at initialization is surjective and the initial output is small enough (Theorem 2.4), and to a local minimum when the over-parameterization is dropped (Theorem 2.5).
- For a two-layer network with $m$ units and an output scaling that depends on $m$, and an initialization with zero mean output, the lazy regime is reached when the product of the width and the output scale diverges (Section 1.2 and Appendix A.2). An output scale of one over the width is the critical one: with it the dynamics converge to the [[Mean-field limit]] instead (Section 1.2).
- Experiments on CIFAR-10: as the output scale grows, the accuracy of the VGG-11 falls and reaches a plateau (Figure 3(a)); the wide linearized VGG-11 and ResNet-18 reach 61.7% and 56.7% test accuracy against 89.7% and 91.0% for the same widened architectures trained at scale one (Figure 3(b)).

## Limits

- Several results assume that the model output is zero at initialization and that the model and the loss are smooth, and they describe gradient flow rather than discrete gradient descent.
- The paper argues that a large scale makes essentially any parametric model whose output is close to zero at initialization trainable in the lazy regime; Section 1.2 notes that its criterion, the [[Inverse relative scale|inverse relative scale]] at initialization, only gives a sufficient condition, and that lazy training could occur even when that quantity is large. It does not identify a large scale with a large width.
- The degradation of convolutional networks is observed on two architectures on CIFAR-10 without batch normalization; it is empirical evidence, not a theorem.
