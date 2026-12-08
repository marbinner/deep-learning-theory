---
type: result
summary: For fully connected, convolutional and wide residual networks, the observed training trajectories of outputs and weights agree with the closed-form dynamics of the network's first-order Taylor expansion at initialization.
rigor: empirical
provenance: published
source: "[[lee2019wide]]"
locator: "Section 3, Figures 3 and 4, and Appendix A, Figure S2"
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

The first-order Taylor expansion of a network around its initialization has closed-form dynamics under gradient flow on the squared loss. Comparing those dynamics with the trained network:

- A fully connected ReLU network with 5 hidden layers of width 2048, trained by full-batch gradient descent with learning rate 0.01 on a binary CIFAR-10 task with 256 examples, follows the linearized dynamics closely in its outputs and in individual weights.
- A tanh convolutional network with 3 hidden layers of channel width 512, an MSE loss and a momentum optimizer, and a wide residual network with channel width 1024 trained by SGD with momentum on all 50,000 CIFAR-10 examples, follow their linearized dynamics in the same way.
- The discrepancy between the two models falls as the width grows and grows with the size of the dataset.

## Method

The source trains each network and its linearization on the same data and compares the trajectories of outputs, weights and loss; the width and the size of the dataset are varied, with the dataset size ranging from 32 to 4096 (Section 3 and Figure S5).

## Remarks

- The agreement is an empirical observation at finite width, not a theorem; the theorems of the source are asymptotic in the width.
- For finite networks the empirical kernel at initialization predicts the dynamics more accurately than the limiting kernel, because the former differs from the limiting kernel by $O(1/\sqrt{n})$ while it changes during training by $O(1/n)$ (Section 3).
