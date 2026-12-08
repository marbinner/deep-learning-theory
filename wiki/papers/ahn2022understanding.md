---
type: paper
title: "Understanding the unstable convergence of gradient descent"
authors: [Kwangjun Ahn, Jingzhao Zhang, Suvrit Sra]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning, PMLR 162:247-257"
arxiv: "2204.01050"
doi: 10.48550/arXiv.2204.01050
summary: Shows that gradient descent cannot converge to a stationary point whose sharpness exceeds two over the step size, and identifies forward-invariant sets as a reason it can still make progress in practice.
review: draft
---

## What it shows

- For a twice differentiable loss, if every stationary point has a negative Hessian eigenvalue or a sharpness above $2/\eta$, then for almost every initialization gradient descent does not converge to a stationary point.
- A loss with weight decay whose network is positively homogeneous in some of its parameters has no stationary point when those parameters are non-zero.
- A modified quadratic, and networks with activation functions, can have a compact forward-invariant set near the minimum, which prevents complete divergence in the unstable regime.
- In the unstable regime the relative progress ratio oscillates around zero, and the directional smoothness along the update is close to $2/\eta$.
- The paper extends the relative-progress relation to stochastic gradient descent.

## Limits

- The non-convergence theorem is a statement about stationary points and almost every initialization; it does not say that the loss cannot decrease.
- The forward-invariant-set explanation is illustrated by examples and experiments rather than proved for a general network.
- The paper treats constant step size and does not characterize the trajectory at the edge of stability as precisely as later work.
