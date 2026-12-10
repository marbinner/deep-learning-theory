---
type: paper
title: "Curriculum Learning by Transfer Learning: Theory and Experiments with Deep Networks"
authors: ["Daphna Weinshall", "Gad Cohen", "Dan Amir"]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML 2018), pp. 5238–5246"
arxiv: "1802.03796"
summary: Proves the linear-regression convergence result for an ideal curriculum, then ranks examples by the confidence of a transfer classifier and reports faster early training in convolutional networks, with a final-accuracy gain on harder tasks.
review: draft
---

## What it shows

- The paper defines the ideal difficulty score and stochastic curriculum learning, a variation on SGD in which easier examples are favoured at the beginning of training and the bias is decreased on a schedule (Section 2.1, Definitions 1 and 2).
- It proves for linear regression that the expected convergence rate decreases with the ideal difficulty score (Theorem 1), and that at a fixed score, with a small step size and a condition on the density, it increases with the loss under the current hypothesis (Theorem 2); the second result is false when the score is not fixed, under continuity of the data distribution and realizability of the optimum (Theorem 3).
- It ranks examples by the margin of an SVM trained on the penultimate-layer representation of a pre-trained network, and schedules them with a fixed or an adaptive step (Section 3.1).
- On CIFAR-100 subsets and STL-10, with a large and a small convolutional network, it reports that curriculum learning always speeds up the beginning of training, and that it improves final accuracy only when the task is relatively difficult, as with the small network (Section 3.2, Figures 3 and 4).
- The paper reports that curriculum learning is least affected by excessive regularization, although too much regularization always harms performance (Section 3.2, Results).

## Limits

The experiments are on two image data sets and two convolutional architectures, with a curriculum derived from a pre-trained network, so the observations are tied to that transfer setup. The theoretical results are for convex linear regression, and the paper says they do not by themselves explain the effect on final accuracy in deep networks (Section 4). The paper reports no theorem about convolutional networks.
