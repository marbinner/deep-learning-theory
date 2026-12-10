---
type: paper
title: "Algorithmic Regularization in Learning Deep Homogeneous Models: Layers are Automatically Balanced"
authors: [Simon S. Du, Wei Hu, Jason D. Lee]
year: 2018
venue: Advances in Neural Information Processing Systems 31 (NeurIPS 2018)
arxiv: "1806.00900"
summary: Proves that gradient flow keeps the difference between the squared norms of the incoming and outgoing weights of every unit constant, so that a deep homogeneous network stays balanced without an explicit penalty.
review: draft
---

## What it shows

- For a fully connected feed-forward network with `N` layers, no bias terms and a homogeneous activation after each of the first `N-1` layers, gradient flow on any differentiable loss keeps the difference of the squared norms of the weights into and out of every unit constant: [[Gradient flow preserves the difference of the incoming and outgoing weight norms of a unit]] (Theorem 2.1).
- Summing over the units of a layer gives the same statement for the squared Frobenius norms of successive weight matrices (Corollary 2.1), and for a linear layer the stronger statement that $W^{(l)} W^{(l)\top} - W^{(l+1)\top} W^{(l+1)}$ is constant (Theorem 2.2).
- The statement extends to convolutional and other sparse or shared-weight networks, layer by layer (Theorem 2.3).
- Uses the conservation law to prove that gradient descent with vanishing step sizes on an unregularized asymmetric matrix factorization converges to a global optimum (Theorem 3.1), and that with a constant step size the rank-one case converges at a linear rate (Theorem 3.2).
- Reports experiments on a three-layer ReLU network in which the differences of the squared Frobenius norms stay small over 10,000 iterations, from a balanced and from an unbalanced initialization (Section 4, Figure 2).

## Limits

The conservation laws are exact for gradient flow, that is, in the limit of a vanishing step size; the paper's experiments with a positive step size show the differences staying small rather than constant, and it does not bound the change per step in general. The matrix version of Theorem 2.2 needs a linear activation between the two layers. The convergence theorems are for the asymmetric matrix factorization problem, not for a general deep network.
