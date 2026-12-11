---
type: paper
title: "Low-rank Solutions of Linear Matrix Equations via Procrustes Flow"
authors: [Stephen Tu, Ross Boczar, Max Simchowitz, Mahdi Soltanolkotabi, Benjamin Recht]
year: 2016
venue: "Proceedings of The 33rd International Conference on Machine Learning, PMLR 48, 964-973"
url: https://proceedings.mlr.press/v48/tu16.html
arxiv: "1507.03566"
summary: Shows that a projected-gradient initialization followed by gradient descent on the factorized objective recovers a low-rank matrix from linear measurements under a restricted isometry property, at a geometric rate.
review: draft
---

## What it shows

- Introduces Procrustes Flow: an initialization by projected gradient steps on the rank-`r` matrices, followed by gradient descent on the factorized squared error, for a positive semidefinite target (Algorithm 1, Section 2).
- Proves that with the restricted isometry property of order six times the rank and constant at most one tenth, and an initialization of at least `log(sqrt(r) kappa) + 2` projected-gradient steps, the initialization reaches a distance of at most a quarter of the smallest singular value of the factor, and gradient descent from there converges to the target at a geometric rate (Theorem 3.2, Section 3.1).
- Gives the corresponding theorem for rectangular matrices, with two factors and a regularizer that balances them, under the constant one twenty-fifth (Theorem 3.3, Section 3.2).
- Observes that for Gaussian measurements the number of measurements needed is of order `(n_1 + n_2) r`, a constant factor more than the number of parameters of a rank-`r` matrix (Section 1 and Section 3.2).

## Limits

The theorems are for exact, noiseless measurements and a planted target of rank exactly `r`; the paper does not treat noise. The convergence rate depends on the condition number of the target, and the guarantee needs a specific initialization, not an arbitrary one. The constants in the theorems are not optimized, which the paper says itself.
