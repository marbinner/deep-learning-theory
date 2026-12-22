---
type: paper
title: "Learning quadratic neural networks in high dimensions: SGD dynamics and scaling laws"
authors: [Gérard Ben Arous, Murat A. Erdogdu, Nuri Mert Vural, Denny Wu]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2508.03688"
doi:
summary: "Derives the risk of a two-layer network with quadratic activation during training on a wide quadratic teacher with power-law weights, for gradient flow and for a form of online SGD that keeps the weight vectors orthonormal."
review: draft
---

## What it shows

The inputs are standard Gaussian. The teacher is a sum of $P$ squares of orthogonal projections, where $P$ grows as a power of the dimension below one, and the weight of the $k$-th square is $k^{-\gamma}$. The student is a network of $m$ quadratic units.

> [!notation]
> - $P$ — the number of units of the teacher.
> - $\gamma$ — the exponent with which the weights of the teacher fall.

- **Theorem 1 and Corollary 1**: under gradient flow the $k$-th direction is learned at a time proportional to $k^{\gamma}$, and the risk is the sum of the squared weights that are still missing. For $\gamma > 1/2$ and a student of fixed width, the limit of the risk is within constant factors of a power of time plus a power of the width ([[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights]]).
- **Theorem 2 and Corollary 2**: online SGD that keeps the weight vectors orthonormal, followed by a small least-squares fit, has the same curve, and it needs a number of examples that is linear in $d$ up to logarithms when $\gamma > 1/2$ ([[SGD on orthonormal weight matrices follows the gradient-flow risk curve of a wide quadratic teacher]]).
- **Figure 4 and Appendix A**: in runs of gradient descent on the population loss with ReLU units, the loss first drops and then falls with an exponent near the one of the quadratic theory.

## Limits

- The decaying power law is for $\gamma > 1/2$, and there the student has a fixed width. Only finitely many directions are learned, although the teacher grows with the dimension. When the student grows with the teacher, for $\gamma < 1/2$, the curve is one minus a power of time.
- The theorem on SGD is not about plain SGD. After every step the weight matrix is put back among the matrices with orthonormal columns, and a last fit on fresh examples sets the lengths. That plain SGD has the same curve is a conjecture of the paper (Remark 3).
- For $\gamma > 1/2$ the probability that the theorems fail is of the order of $1/m^2$. It does not go to zero with the dimension.
- The activation is quadratic. Several activations of practical use, among them the ReLU, have a linear part as well, and the paper has simulations for them and no theorem.
