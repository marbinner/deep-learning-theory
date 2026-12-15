---
type: paper
title: "Understanding Optimization in Deep Learning with Central Flows"
authors: [Jeremy M. Cohen, Alex Damian, Ameet Talwalkar, J. Zico Kolter, Jason D. Lee]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2410.24206"
summary: Derives central flows, differential equations for the time-averaged trajectories of gradient descent and adaptive optimizers at the edge of stability, and shows empirically that they track long-term training.
review: draft
---

## What it shows

- Introduces the central flow of gradient descent as a projected gradient flow constrained to the stable set $\mathbb{S}_\eta=\{\theta:\lambda_{\max}(H(\theta))\le 2/\eta\}$ (Definition 5, Appendix A.2.3).
- Derives heuristically the differential equation in the case of one unstable eigenvalue, where the implicit sharpness penalty has strength set by the variance of the oscillations (Section 3.2.1).
- Proves that the loss decreases monotonically along the gradient descent central flow (Proposition 1), and at least as slowly as along gradient flow (Proposition 2).
- Reports experiments on a CNN, a ResNet, a Vision Transformer, an LSTM, a sequence Transformer and a Mamba model, on a subset of CIFAR-10 and a synthetic sorting task, with squared and cross-entropy loss, in which central flows track the weight-space trajectory, the oscillation covariance and the time-averaged loss curve (Section 6, Appendix E).
- Extends the framework to Scalar RMSProp and RMSProp, deriving central flows that implicitly adapt the step size to the local curvature and regularize sharpness (Sections 4 and 5).

## Limits

- The derivations are informal, and the paper says its claim that the flows approximate the optimizers is supported empirically rather than proved (Sections 3.2.4 and 8).
- The analysis is for deterministic full-batch training and does not cover stochastic optimization or momentum (Section 8).
- The approximation degrades as the learning rate grows large, when higher-order terms matter, with non-smooth components such as ReLU or max pooling, and at large loss spikes; it is generally more accurate for squared loss than for cross-entropy loss (Section 6.1).
- Discretizing the central flows is computationally expensive, so experiments are on small networks and datasets (Sections 6 and 8).
