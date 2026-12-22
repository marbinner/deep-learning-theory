---
type: paper
title: "Full-Batch Gradient Descent Outperforms One-Pass SGD: Sample Complexity Separation in Single-Index Learning"
authors: [Filip Kovačević, Hong Chang Ji, Denny Wu, Mahdi Soltanolkotabi, Marco Mondelli]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026"
arxiv: "2602.02431"
summary: "Shows that full-batch gradient descent learns a single-index model with a truncated square from a number of samples in proportion to the dimension, where one-pass SGD needs a logarithm more."
review: draft
---

## What it shows

- Studies a single-index model with a quadratic activation on Gaussian inputs, for which one-pass SGD needs of the order of $d\log d$ samples.
- Gradient flow on the sphere with the correlation loss, which stands for full-batch gradient descent there, needs this logarithm too (Theorem 3.1). With a truncated activation it does not: from samples in proportion to $d$ it ends at a large overlap, but not at the target (Theorem 3.2).
- For the squared loss and a square cut off at a large constant, gradient descent from a very small random start reaches the target at a geometric rate after at most of the order of $\log d$ steps, with samples in proportion to $d$ (Theorem 4.1).

## Limits

- The start in Theorem 4.1 is uniform on a sphere of the radius $d^{-15}$. The authors say that a smaller power would do at the cost of a longer proof.
- The time of the escape is bounded from above. Its law is not described.
