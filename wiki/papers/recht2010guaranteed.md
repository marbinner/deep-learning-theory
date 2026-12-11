---
type: paper
title: "Guaranteed Minimum-Rank Solutions of Linear Matrix Equations via Nuclear Norm Minimization"
authors: [Benjamin Recht, Maryam Fazel, Pablo A. Parrilo]
year: 2010
venue: "SIAM Review, 52(3), 471-501"
arxiv: "0706.4138"
doi: 10.1137/070697835
summary: Shows that nuclear norm minimization recovers a minimum-rank matrix under a restricted isometry property, which random measurements have at a number of measurements proportional to the degrees of freedom.
review: draft
---

## What it shows

- Introduces the restricted isometry property for linear maps on matrices: the `r`-restricted isometry constant of a map is the smallest number by which the map distorts the Frobenius norm of every matrix of rank at most `r` (Definition 3.1, Section 3).
- Proves that if the constant of order twice the rank is below one, the planted matrix of rank `r` is the only matrix of rank at most `r` that satisfies the measurements (Theorem 3.2, Section 3).
- Proves that if the constant of order five times the rank is below one tenth, the minimum nuclear norm solution of the measurements is the planted matrix itself (Theorem 3.3, Section 3).
- Proves that a random linear map that is isometric in expectation and concentrates satisfies the restricted isometry property with constant at most the given one, with probability at least one minus an exponential in the number of measurements, once that number is at least a constant times `r(m + n) log(mn)` (Theorem 4.2, Section 4). The Gaussian ensemble, the symmetric Bernoulli ensemble and the sparse-sign ensemble are examples (Section 4).
- Discusses interior point, projected subgradient and low-rank factorization algorithms for the nuclear norm problem (Section 5), and reports numerical experiments in which a sharp transition to perfect recovery occurs at about `2r(m + n - r)` measurements, fewer than the analysis guarantees (Section 6).

## Limits

The recovery theorems are stated for exact, noiseless measurements and a matrix of rank at most `r`; the paper says in Section 7 that it does not treat noisy measurements. The condition on the measurement operator is deterministic but not checkable in general, and the guarantee that random ensembles satisfy it is asymptotic in the sizes. The paper does not construct a measurement operator outside the restricted isometry property for which nuclear norm minimization fails: its experiments show a transition from failure to recovery as the number of measurements grows, and it leaves the exact location of that transition open.
