---
type: paper
title: "A convergence analysis of gradient descent for deep linear neural networks"
authors: [Sanjeev Arora, Nadav Cohen, Noah Golowich, Wei Hu]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1810.02281"
summary: Proves that gradient descent on a deep linear network over whitened data reaches the global minimum at a linear rate when the initial weights are approximately balanced and the initial end-to-end matrix is far from rank deficiency.
review: draft
---

## What it shows

- With whitened inputs the training problem is to approximate the input-output covariance matrix by a product of weight matrices (Section 2).
- Defines approximately balanced weights and the deficiency margin of a matrix with respect to the target, and shows that the deficiency margin is preserved along the trajectory of gradient descent (Definitions 1 and 2, Claim 1).
- Proves that if the initial weights are approximately balanced to a tolerance that shrinks with depth, and the initial end-to-end matrix has a positive deficiency margin, then gradient descent with a small enough learning rate reduces the loss to any target accuracy within a number of iterations proportional to the logarithm of the initial loss, at a rate that improves as the margin grows (Theorem 1).
- Both conditions are necessary in the sense that violating either can make gradient descent fail to converge (Appendix C).
- Hidden layers must be no narrower than the smaller of the input and output dimensions (Section 3.2.1).
- For scalar regression, a balanced initialization of a random end-to-end matrix meets the conditions with constant probability (Theorem 2, Procedure 1).
- Reports experiments in which balanced initialization makes convergence fast over a wide range of initialization scales, for three-layer and eight-layer linear networks and, outside the theory, for a nonlinear network trained by stochastic gradient descent (Section 4).

## Limits

The guarantee is about reaching the global minimum, not about which minimum or which internal representation is reached, and it says nothing about the order in which the singular modes are learned. It requires whitened data, hidden layers no narrower than the smaller of the input and output dimensions, and an initialization that already satisfies its two conditions. Convergence under the customary layer-wise independent Gaussian initialization is left open for more than one output.
