---
type: paper
title: "Analyzing Sharpness along GD Trajectory: Progressive Sharpening and Edge of Stability"
authors: [Zhouzi Li, Zixuan Wang, Jian Li]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2207.12678"
doi: 10.48550/arXiv.2207.12678
summary: Analyzes the sharpness along a gradient descent trajectory in phases, and under assumptions proves that a two-layer fully connected linear network shows progressive sharpening until its sharpness reaches one over the step size.
review: draft
---

## What it shows

- Empirically, the norm of the output layer weight and the sharpness move in the same direction at most times along the trajectory, for two-layer linear networks, five-layer tanh networks and ResNet-18; the paper uses this as an indicator and as one of its assumptions.
- Under assumptions on the eigenvalues of the data Gram matrix, on the projections of the targets onto its eigenvectors, and on the step size, the paper proves that for a two-layer fully connected linear network trained with [[Squared loss|mean squared error]], the sharpness increases strictly at each step until it first reaches $1/\eta$ (Theorem 3, Appendix C; the informal Theorem 1 states the same increase under Assumptions 4.1 and 4.2, with the same termination at $1/\eta$ or a small loss). The width has to grow like $n^2$ in the number of samples, and the proof reaches the threshold $1/\eta$, not $2/\eta$.
- The analysis divides the trajectory into phases by how the sharpness changes and, under the assumption that the norm of the output layer weight moves with the sharpness (Assumption 3.1), accounts for the sharpness in each phase.

## Limits

- The proof is for a two-layer fully connected linear network with mean squared error and a specific initialization; the paper itself lists the extension to nonlinear networks and to the threshold $2/\eta$ as open.
- The result is conditional: without the assumptions on the spectrum of the data Gram matrix, on the alignment of the targets with it, and on the step size, nothing is proved.
- The paper was published at NeurIPS 2022; the arXiv page itself shows no journal or conference reference.