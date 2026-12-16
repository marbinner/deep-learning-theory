---
type: paper
title: "Alternating Gradient Flows: A Theory of Feature Learning in Two-layer Neural Networks"
authors: [Daniel Kunin, Giovanni Luca Marchetti, Feng Chen, Dhruva Karkada, James B. Simon, Michael R. DeWeese, Surya Ganguli, Nina Miolane]
year: 2025
venue: "Advances in Neural Information Processing Systems (NeurIPS) 2025"
arxiv: "2506.06489"
summary: Introduces alternating gradient flows, a utility-maximization and cost-minimization approximation of feature learning in two-layer networks from small initialization.
review: draft
---

## What it shows

- Introduces Alternating Gradient Flows (AGF), which approximates gradient flow in two-layer networks from small initialization as alternating steps: dormant neurons maximize a utility function that measures correlation with the residual, and active neurons minimize the loss (Section 2, Equation 1 and Algorithm 1).
- Proves that AGF converges to the sequence of the Pesme and Flammarion algorithm, and therefore to the saddle-to-saddle trajectory of gradient flow, for diagonal linear networks as the initialization scale goes to zero (Section 3, Theorem 3.1).
- Conjectures that a two-layer fully connected linear network with Gaussian inputs and general input covariance `\Sigma_{xx}`, trained by gradient flow in the vanishing-initialization limit, learns one rank at a time in the order fixed by the eigenvectors of `\Sigma_{yx}\Sigma_{xx}^{-1}\Sigma_{yx}^\top`, where `\Sigma_{yx}` is the input-output cross-covariance (Section 4, Conjecture 4.1); reports that it recovers the earlier sequence when `\Sigma_{xx}` commutes with `\Sigma_{yx}^\top\Sigma_{yx}` and that Figure 4 supports it empirically.
- Recovers the sequential principal-component learning of an attention-only linear transformer and predicts that a two-layer quadratic network trained on modular addition learns Fourier frequencies in decreasing order of the encoding's Fourier magnitude (Sections 4 and 5, Theorems 5.1 and 5.2).
- Reports that AGF matches gradient-descent loss curves and jump times in its experiments at small initialization, including on a subset of CIFAR-10 at small width (Figure 7 and Section 6).

## Limits

- The correspondence between AGF and gradient flow is proved for diagonal linear networks and, in fully connected linear networks, under the commuting-covariance assumption (Appendix D); the paper states that whether it always holds in the vanishing-initialization limit is open and may fail in more general settings (Section 6).
- The conjecture for fully connected linear networks with general input covariance is proved when the input covariance `\Sigma_{xx}` commutes with `\Sigma_{yx}^\top\Sigma_{yx}` and remains open when `\Sigma_{xx}` and `\Sigma_{yx}^\top\Sigma_{yx}` do not commute; the paper reports empirical support from Figure 4 for the non-commuting case.
- AGF is formulated for two-layer networks; the paper says extending it to deeper and more realistic architectures and connecting it to multi-index and teacher-student models where population-level transitions are not captured remain open directions (Section 6).
