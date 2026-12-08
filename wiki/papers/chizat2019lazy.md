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
- Theorems 2.2 to 2.5 compare the gradient flow of the scaled objective with that of its linearization: for a large scale the two paths stay close, and with a strongly convex loss and a surjective differential the lazy flow converges linearly.
- For a two-layer network with $m$ units and an output scaling that depends on $m$, the lazy regime is reached when the product of the width and the output scale diverges (Section 1.2 and Appendix A.2). An output scale of one over the width is the critical one: with it the dynamics converge to the [[Mean-field limit]] instead (Section 1.2).
- Experiments on CIFAR-10: as the output scale grows, the accuracy of VGG-11 and ResNet-18 falls and reaches a plateau; the wide linearized models reach 61.7% and 56.7% test accuracy against 89.7% and 91.0% for the standard models (Figure 3).

## Limits

- Several results assume that the model output is zero at initialization and that the model and the loss are smooth, and they describe gradient flow rather than discrete gradient descent.
- The paper shows that a large scale produces lazy training for any model; it does not identify a large scale with a large width.
- The degradation of convolutional networks is observed on two architectures on CIFAR-10 without batch normalization; it is empirical evidence, not a theorem.
