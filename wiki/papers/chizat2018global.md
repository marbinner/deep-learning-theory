---
type: paper
title: "On the global convergence of gradient descent for over-parameterized models using optimal transport"
authors: [Lénaïc Chizat, Francis Bach]
year: 2018
venue: Advances in Neural Information Processing Systems 31 (NeurIPS 2018)
arxiv: "1805.09545"
summary: Shows that a many-particle gradient flow converges to the Wasserstein gradient flow of a measure-valued objective, and proves global convergence under a homogeneity and an initialization condition.
review: draft
---

## What it shows

- Formulates training as the minimization of a convex function of a measure, with a loss term that depends on the integral of a feature map against the measure and a regularization term, over nonnegative measures on a parameter space.
- Defines the particle gradient flow for a mixture of particles and proves that its many-particle limit is the Wasserstein gradient flow of the objective (Theorem 2.6).
- Proves that if the flow converges, and the initial support separates two spheres (in the 2-homogeneous case) or two parallel slices of the parameter space (in the partially 1-homogeneous case), then the limit is a global minimizer of the objective (Theorems 3.3 and 3.5).
- Applies the result to single-hidden-layer networks with sigmoid and ReLU activations (Propositions 4.2 and 4.3) and to sparse deconvolution.
- Reports numerical experiments on several synthetic problems in which a slight over-parameterization suffices to find global minimizers within optimization error (Section 4.3).

## Limits

The convergence results are asymptotic and non-quantitative: they describe a continuous-time gradient flow in the many-particle limit. The global convergence theorem assumes that the flow converges and that the initialization satisfies the separation condition.