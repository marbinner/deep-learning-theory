---
type: paper
title: "Stochastic gradient descent in high dimensions for multi-spiked tensor PCA"
authors: [Gérard Ben Arous, Cédric Gerbelot, Vanessa Piccolo]
year: 2024
venue: arXiv preprint
arxiv: "2410.18162"
summary: "Proves that online SGD from a random start finds several planted directions of a tensor one after another, in an order that the start and the signal strengths set, and how many samples that takes."
review: draft
---

## What it shows

- Studies online SGD on orthonormal weight vectors for a tensor with several orthogonal planted directions, with a fresh noisy copy at every step (Section 1.1).
- For tensors of order three and more, the overlaps become large one after another. Each one that does pushes down the others in its row and column. The order is found by a greedy rule from the overlaps at the start and the signal strengths (Theorems 1.5 and 1.8).
- For matrices, all directions are found if the signal strengths differ enough (Theorem 1.9). If they are equal, the space that they span is found and not the single directions.

## Limits

- The learning rate is small, so that the overlaps follow the equation of the mean gradient.
- For tensors of odd order an overlap that is negative at the start can stay near zero, so not all directions need be found (Remark 1.6).
- The theorems say how many samples are enough and give the order of the times at which the directions are found (Theorem 1.8), but not their constants or their law.
