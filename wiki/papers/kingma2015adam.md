---
type: paper
title: "Adam: A Method for Stochastic Optimization"
authors: [Diederik P. Kingma, Jimmy Lei Ba]
year: 2015
venue: International Conference on Learning Representations (ICLR)
arxiv: "1412.6980"
summary: Introduces Adam, a stochastic optimizer that scales the step in each coordinate by running averages of the gradient and of its square.
review: draft
---

## What it shows

- Introduces [[Adam]], an algorithm for first-order gradient-based optimization of stochastic objective functions that is based on adaptive estimates of lower-order moments (Algorithm 1).
- Gives default settings that the authors found good for the machine learning problems they tested: a step size of 0.001, decay rates 0.9 and 0.999 for the two averages, and a constant of $10^{-8}$ in the denominator.

## Limits

The convergence analysis of the paper, in its Section 4, is for online convex programming, so it does not cover the training of a neural network.
