---
type: paper
title: "A mean field view of the landscape of two-layer neural networks"
authors: [Song Mei, Andrea Montanari, Phan-Minh Nguyen]
year: 2018
venue: Proceedings of the National Academy of Sciences 115(33), E7665–E7671
arxiv: "1804.06561"
doi: 10.1073/pnas.1806579115
summary: Proves that the SGD dynamics of a two-layer network is captured by a nonlinear PDE on the distribution of its neurons in the limit of large width.
review: draft
---

## What it shows

- Considers a two-layer network whose output is the average of the outputs of its neurons, trained by one-pass SGD on the square loss.
- Rewrites the population risk as a functional of the empirical distribution of the neurons, and shows that it is convex in that distribution.
- Proves that the empirical distribution of the parameters converges to the solution of a nonlinear PDE, the distributional dynamics, when the width tends to infinity and the step size tends to zero (Theorem 3).
- Shows that noisy SGD converges to the unique minimizer of a regularized free energy in the limit of large width (Theorems 4 and 5).
- Analyses two Gaussian classification problems in which SGD reaches a near-optimal population risk after a number of samples independent of the width (Theorems 1 and 2).

## Limits

The analysis is for two-layer networks. The noiseless dynamics is not proved to converge to a global optimum in general; the paper gives stability conditions for fixed points containing a point mass (Theorems 6 and 7). The quantitative error bound of Theorem 3 grows exponentially with the time horizon.