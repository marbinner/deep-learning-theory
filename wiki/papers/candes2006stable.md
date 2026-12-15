---
type: paper
title: "Stable Signal Recovery from Incomplete and Inaccurate Measurements"
authors: [Emmanuel J. Candès, Justin K. Romberg, Terence Tao]
year: 2006
venue: "Communications on Pure and Applied Mathematics 59(8), 1207-1223"
arxiv: "math/0503066"
doi: 10.1002/cpa.20124
summary: Proves that l1-norm minimization recovers a sparse signal from noisy linear measurements to within the noise level under a restricted isometry condition, and bounds the number of Gaussian measurements needed.
review: draft
---

## What it shows

- Section 1.1: the sparse recovery problem from linear measurements `y = A x_0`, the program `(P_1)` minimizing the $\ell_1$ norm subject to `Ax = y`, and the `S`-restricted isometry constant of `A`.
- Section 1.2, Theorem 1: if the restricted isometry constants satisfy `\delta_{3S} + 3\delta_{4S} < 2`, then for every `S`-sparse signal and every perturbation whose $\ell_2$ norm is at most a noise level, the solution of `(P_2)` minimizing the $\ell_1$ norm subject to the same bound on the residual has error at most a constant times the noise level; the constant depends only on the restricted isometry constant of order `4S`.
- Section 1.2, Theorem 2: under the same hypothesis, for an arbitrary signal the error of `(P_2)` is at most a constant times the noise level plus another constant times the $\ell_1$ norm of the error of the best `S`-term approximation, divided by $\sqrt{S}$.
- Section 1.3: random matrices with independent Gaussian entries of mean zero and variance $1/n$ satisfy the condition of Theorem 1 with overwhelming probability when the sparsity is at most a constant times `n / log(m/n)`; a similar bound is stated for random Fourier rows and for rows of an orthonormal matrix in terms of mutual coherence.

## Limits

The recovery guarantees are deterministic statements conditional on the restricted isometry constants of the measurement matrix; the random matrix results are stated in Section 1.3 with constants that the paper does not make explicit. The numerical experiments of Section 3 are simulations on specific signals and images, not proofs of the bounds.
