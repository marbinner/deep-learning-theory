---
type: paper
title: "Implicit Regularization in Matrix Factorization"
authors: [Suriya Gunasekar, Blake Woodworth, Srinadh Bhojanapalli, Behnam Neyshabur, Nathan Srebro]
year: 2017
venue: Advances in Neural Information Processing Systems 30 (NIPS 2017)
arxiv: "1705.09280"
summary: Conjectures that gradient flow on a factorized matrix regression converges to the minimum nuclear norm solution as the initialization goes to zero, proves it for commuting measurements, and gives empirical evidence.
review: draft
---

## What it shows

- Studies an underdetermined matrix regression problem, fitting a linear map of a positive semidefinite matrix $Z = UU^\top$ by gradient flow on the factor $U$.
- Conjectures that for any full-rank initialization, if the limit of the gradient flow as the initialization is scaled to zero exists and is a global optimum, then it is a minimum nuclear norm solution.
- Proves the conjecture when the measurement matrices commute (Theorem 1), and gives the analogous statement for a vector problem with a squared parameterization (Corollary 2).
- Reports experiments on matrix reconstruction, matrix completion, the MovieLens dataset, and an exhaustive search over small problems.

> [!notation]
> - $Z$ — the positive semidefinite matrix being recovered.
> - $U$ — the factor matrix, with $Z = UU^\top$.

## Limits

The paper states the general case as a conjecture and proves it only for commuting measurement matrices. The analysis is of gradient flow with the initialization sent to zero; the paper observes that a finite step size and a finite initialization can select other solutions.
