---
type: paper
title: "Gradient Descent with Random Initialization: Fast Global Convergence for Nonconvex Phase Retrieval"
authors: [Yuxin Chen, Yuejie Chi, Jianqing Fan, Cong Ma]
year: 2019
venue: "Mathematical Programming 176(1-2), 5-37"
arxiv: "1803.07726"
doi: 10.1007/s10107-019-01363-6
summary: "Proves that gradient descent on one fixed Gaussian sample solves phase retrieval from a random start within a number of steps of order the logarithm of the dimension, and then converges at a linear rate."
review: draft
---

## What it shows

- Studies full-batch gradient descent with a constant step size on the squared loss of phase retrieval: a vector is to be found, up to its sign, from the squares of its products with Gaussian inputs, without noise (Section 1).
- From a Gaussian random start the distance to the vector is below a small constant after a number of steps of order $\log d$, and then falls at a linear rate, if the number of samples is at least $d$ times a power of $\log d$ (Theorem 1). Theorem 2 has the power 13.
- The proof follows the part of the weights along the vector and the size of the rest through approximate equations for the whole escape. It compares the run with runs that leave out one sample or flip signs.

## Limits

- The number of steps is bounded up to a constant. Its law over random starts is not described.
- Theorem 2 asks for a step size and a start whose size is matched to that of the vector. By Theorem 3 the size of the start can be estimated from the data.
