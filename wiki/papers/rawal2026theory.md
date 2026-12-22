---
type: paper
title: "A Theory of Saddle Escape in Deep Nonlinear Networks"
authors: [Divit Rawal, Michael R. DeWeese]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.01288"
summary: Proves how long a deep network with a smooth activation takes to leave the saddle at the origin; the time depends on how many of its layers start small, and all directions of a teacher take part in the escape together.
review: draft
---

## What it shows

- Along gradient flow the difference of the squared norms of two successive layers drifts at a rate given by $x \varphi'(x) - \varphi(x)$ for the activation $\varphi$, which is zero for homogeneous activations: [[The norms of successive layers of a smooth network drift apart by the homogeneity defect of its activation]] (Theorem 3.1). Near the origin the drift is of high order.
- Suppose that the first few layers start at a small scale and the rest at order one. The time of the first escape then grows as a constant, as the logarithm of the inverse scale, or as a power of it, according to whether one, two or more layers start small: [[The time of the first escape of a deep smooth network is set by the number of layers that start small]] (Theorem 4.2, Corollaries 4.3 and 4.4). The total depth and the width change only constants.
- With one output there is one escape and not one for each direction of a teacher. At the escape the linear overlaps of the network with these directions stand in ratios that the data and the teacher fix: [[The ridge features of a teacher leave the first saddle of a scalar-output deep network together]] (Corollary 5.3).
- Runs of the population gradient flow at finite width agree, after one constant is fitted for each number of small layers (Figure 1). Further figures vary the covariance and the angles between the features. On the inputs of MNIST and CIFAR-10 the law predicts the escape times with the strength of the signal read off from the sample (Figure 3). It also holds there for gradient descent on the full batch and for minibatch SGD (Appendix A.3), and the scaling was tested for GELU and SiLU beside tanh (Appendix A.2).

## Limits

- Only the first escape is covered. What the network does after it, when the nonlinear part of the target is fitted, is outside the theory (Section 6.2).
- The label must have a nonzero correlation with the input. A target with a zero linear part, such as an even function of Gaussian inputs, is excluded.
- The activation is smooth with a nonzero slope at zero. The ReLU is excluded.
- The theorems are about gradient flow on the squared loss, with one output. With several outputs the correlation is a matrix, and the authors expect that several stages may then appear (Section 6.3).
- The orders of the escape time hide constants that may depend on the width and on the problem.
