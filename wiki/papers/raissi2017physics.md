---
type: paper
title: "Physics Informed Deep Learning (Part I): Data-driven Solutions of Nonlinear Partial Differential Equations"
authors: [Maziar Raissi, Paris Perdikaris, George Em Karniadakis]
year: 2017
venue: "arXiv preprint arXiv:1711.10561"
arxiv: "1711.10561"
summary: "Introduces physics-informed neural networks: networks trained to solve supervised learning tasks while respecting laws of physics described by nonlinear partial differential equations, by adding the PDE residual to the loss."
review: draft
---

## What it shows

- Section 2: the physics-informed neural network: a neural network trained by minimizing a loss that penalizes both the mismatch with data and the residual of the partial differential equation at sampled points, so that the network is a data-efficient universal function approximator that encodes the physical law.
- Sections 3 and 4: continuous-time and discrete-time models for inferring the solution of a partial differential equation, with the residual evaluated by automatic differentiation.
- Section 5: the framework's application to forward and inverse problems, including the inference of the solution and of parameters of partial differential equations, reported as accurate on the problems the source runs.

## Limits

- The paper is a methods paper: it introduces the architecture and its training and demonstrates it numerically, and it states no theorem about the approximation or the convergence of the trained network.
- Its experiments are on the problems the source chooses, and the accuracy it reports is against reference solutions computed by other numerical methods.