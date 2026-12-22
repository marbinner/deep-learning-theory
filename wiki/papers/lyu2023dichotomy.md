---
type: paper
title: "Dichotomy of Early and Late Phase Implicit Biases Can Provably Induce Grokking"
authors: [Kaifeng Lyu, Jikai Jin, Zhiyuan Li, Simon S. Du, Jason D. Lee, Wei Hu]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2311.18817"
summary: "Proves that homogeneous networks trained from a large initialization with a small weight decay first follow a kernel predictor and then change sharply towards a solution of large margin or small norm, which can give grokking."
review: draft
---

## What it shows

- On modular addition with a two-layer ReLU network, a larger initialization or a smaller weight decay delays the jump in test accuracy (Section 2): [[Enlarging the initialization or reducing the weight decay delays the sharp transition of a two-layer ReLU network on modular addition]].
- For smooth homogeneous models trained by gradient flow, the change from the kernel phase to the later phase happens close to the time $\frac{1}{\lambda}\log\alpha$, where $\alpha$ is the scale of the initial weights and $\lambda$ the weight decay. This is proved for binary classification with the exponential loss (Section 3.2) and for regression with the squared loss (Section 3.3): [[Large initialization and small weight decay give a sharp change from kernel to max-margin bias]].
- Diagonal linear networks show both directions. On classification by a sparse linear rule, the test accuracy jumps to 100% late. On data with a large Euclidean margin, it is 100% early and later falls to nearly 50%, which the authors call misgrokking (Section 3.2.3, Figure 1).
- In matrix completion, the kernel phase fills every unobserved entry with zero. For a multiplication table of size 97 with 5% of the entries observed, the training loss is minimized after about 10 steps and the test loss falls sharply only after about $10^6$ steps (Section 3.3.3, Figure 3).
- Without weight decay the two-layer network still groks on modular addition, but not sharply (Appendix B.1): [[Without weight decay a two-layer network on modular addition groks slowly, not sharply]]. With label noise, a drift towards flatter minima can give the late phase (Appendix B.2).

> [!notation]
> - $\alpha$ — the factor by which the initial weights are scaled up.

## Limits

- The theorems are for gradient flow in the limit of a large initialization, with a weight decay that shrinks as a power of its scale, an output of zero at the start and a model that is twice continuously differentiable in its parameters. This excludes ReLU networks, so the modular addition experiments are outside them.
- The late phase is described by the first-order conditions of the margin or norm problem, not by its global minimum. The theorems say nothing about the test error by themselves; the examples link the two phases to it.
- The authors say that a large initialization with a small weight decay "may not be the only source of the dichotomy" (Section 4).
- The modular addition experiments show the direction of the effect of the two hyperparameters. The paper does not fit the time $\frac{1}{\lambda}\log\alpha$ to them.
