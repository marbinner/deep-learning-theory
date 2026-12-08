---
type: paper
title: "A Theoretical Framework for Grokking: Interpolation followed by Riemannian Norm Minimisation"
authors: [Etienne Boursier, Scott Pesme, Radu-Alexandru Dragomir]
year: 2025
venue: NeurIPS 2025
arxiv: "2505.20172"
summary: Proves that gradient flow with vanishing weight decay first follows the unregularised flow to a stationary manifold, then drifts along it towards the parameters of smallest norm.
review: draft
---

## What it shows

- Studies gradient flow on a smooth loss with a small weight decay, under two assumptions on the loss and its stationary set.
- Proves [[Gradient flow with small weight decay has two timescales]]: on any fixed time horizon the regularised flow converges to the unregularised one as the weight decay vanishes, and after a time of order one over the weight decay it follows a Riemannian flow that decreases the squared parameter norm on the stationary manifold.
- Proves [[Gradient flow with small weight decay converges to a minimum-norm stationary point]]: the endpoints converge to the KKT points of the minimum-norm problem on the stationary manifold, and to a strict local minimum of the norm when the slow flow reaches one.
- Gives worked examples for linear regression, matrix completion and diagonal linear networks, and simulations for matrix completion and a two-layer ReLU network: [[Grokking in matrix completion and a two-layer ReLU network]].
- Applies the result to linear regression as the smallest exact case: the unregularised flow reaches the projection of the initialization on the interpolation set, and the slow flow reaches the minimum-norm interpolant.

## Limits

The result is about gradient flow, not gradient descent or stochastic gradient descent, and it takes the weight decay to zero. It assumes bounded trajectories, so it excludes classification losses whose iterates diverge, and it does not itself say that the minimum-norm solution generalizes better. The authors argue that link from the literature rather than proving it.
