---
type: paper
title: "Convergence of Implicit Gradient Descent for Training Two-Layer Physics-Informed Neural Networks"
authors: [Xianliang Xu, Ting Du, Wang Kong, Bin Shan, Ye Li, Zhongyi Huang]
year: 2024
venue: "arXiv preprint arXiv:2407.02827"
arxiv: "2407.02827"
summary: "Proves that randomly initialized implicit gradient descent on an overparameterized two-layer physics-informed neural network converges to a globally optimal solution at a linear rate, with a learning rate that can be chosen freely."
review: draft
---

## What it shows

- The training dynamics of implicit gradient descent on two-layer physics-informed neural networks, in the over-parameterized regime the source proves in.
- A linear convergence rate of randomly initialized implicit gradient descent to a globally optimal solution, under the over-parameterization and conditions the source assumes.

## Limits

- The result is for a two-layer architecture, over-parameterized, in the setting the source states; it is not a statement about deep networks or practical learning rates.
- The paper's claim that implicit gradient descent handles multi-scale problems better is backed by its own experiments on the problems it chooses.