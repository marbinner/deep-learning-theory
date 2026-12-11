---
type: paper
title: "Weight Normalization: A Simple Reparameterization to Accelerate Training of Deep Neural Networks"
authors:
  - Tim Salimans
  - Diederik P. Kingma
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1602.07868"
summary: Introduces weight normalization, which writes each weight vector as a learned gain times a unit-direction vector, and reports that it speeds up the convergence of stochastic gradient descent where batch normalization is less suited.
review: draft
---

## What it shows

- It defines weight normalization: each weight vector of a layer is written as a learned scalar gain times that vector divided by its own length, which decouples the length of the weight vector from its direction; the paper reports that this improves the conditioning of the gradient and leads to improved convergence of the optimization procedure (Section 2).
- It reports that the reparameterization improves the conditioning of the optimization problem and speeds up the convergence of stochastic gradient descent, on supervised image recognition, generative modelling and deep reinforcement learning (Abstract; Section 5).
- Unlike batch normalization it introduces no dependence between the examples of a mini-batch, so it applies to recurrent models and to noise-sensitive applications such as deep reinforcement learning and generative models (Abstract; Section 2.2).

## Limits

The paper reports no theorem: the conditioning claim and the speed-up are described and measured. Its comparison with batch normalization changes the parameterization of the weights, so the reported gains are those of the reparameterization and not of normalization in the sense of rescaling activations by batch statistics.