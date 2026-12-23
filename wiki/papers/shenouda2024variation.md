---
type: paper
title: "Variation Spaces for Multi-Output Neural Networks: Insights on Multi-Task Learning and Network Compression"
authors: [Joseph Shenouda, Rahul Parhi, Kangwook Lee, Robert Nowak]
year: 2024
venue: "Journal of Machine Learning Research 25(231), 1–40"
arxiv: "2305.16534"
summary: "Defines function spaces for networks with vector-valued outputs trained with weight decay, and shows that a layer of a minimizer can be replaced by one with at most as many units as a product of two ranks."
review: draft
---

## What it shows

- **Theorem 10.** Let a deep network minimize the sum of the losses on $n$ training examples plus weight decay on all weights, where the loss is lower semicontinuous in the prediction. Take a layer whose activation is homogeneous. Let $r$ be the dimension of the span of the outputs of its units on the training inputs, and $s$ the dimension of the span of what the layer passes on after its output weights. Then there is a network that also minimizes the objective and whose layer has at most $rs\le n^2$ active units.
- The smaller layer keeps a subset of the directions of the learned units and gives the same outputs on the training inputs. It is the solution of a convex problem, a multi-task lasso on the outputs of the learned units, and the step can be repeated layer by layer (Section 6, Theorem 11).
- The paper states that this improves the bound $n(n+1)$ of [[jacot2022feature]].
- **Theorem 5**, a representer theorem: training over the function space of the paper has a solution that is a network with one hidden layer of width at most $n^2$, and at most $n$ times the number of outputs.
- In experiments, one layer of a trained VGG-19 is reduced from 512 to 99 units (Section 7).

## Limits

- Theorem 10 is about a global minimizer of the objective with weight decay. For a network that is not a minimizer it promises nothing.
- It compares two trained networks. It says nothing about the training run that leads to them, and the smaller layer is computed after training.
- What is said here was read in version 3 on arXiv, of July 2024: Sections 1, 2, 4 and 6, Appendix E, and parts of Sections 7 and 8.

> [!notation]
> - $r$ — the dimension of the span of the units' outputs on the training inputs.
> - $s$ — the dimension of the span of the layer's outputs on the training inputs.
