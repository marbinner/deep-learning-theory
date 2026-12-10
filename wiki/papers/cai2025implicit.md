---
type: paper
title: "Implicit Bias of Gradient Descent for Non-Homogeneous Deep Networks"
authors: [Yuhang Cai, Kangjie Zhou, Jingfeng Wu, Song Mei, Michael Lindsey, Peter L. Bartlett]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025)"
arxiv: "2502.16075"
summary: "Extends the implicit bias of gradient descent from homogeneous to near-homogeneous networks, covering residual connections. The margin increases, the iterates converge in direction, and the limit meets the KKT conditions of a margin problem"
review: draft
---

## What it shows

- For networks that are near-homogeneous — the homogeneous part of the output grows slower than the output itself, as with residual connections and some activations — gradient flow under the exponential loss from a sufficiently small empirical risk induces a normalized margin that increases nearly monotonically.
- The iterates diverge in norm but converge in direction, and the directional limit satisfies the Karush–Kuhn–Tucker conditions of a margin maximization problem.
- The extension from gradient flow to gradient descent with a large step size needs additional technical conditions; for a two-layer network with residual connections the strong separability condition is reached from zero initialization.

## Limits

- The results are asymptotic: they describe the limit of the iterates as the loss falls to zero, not the finite-time behaviour.
- The class is networks that are near-homogeneous in the paper's sense with a definable structure; a network whose output has no dominant homogeneous part is outside it.
- The margin problem that the limit solves is the homogenized one; the paper's KKT statement is about that problem.