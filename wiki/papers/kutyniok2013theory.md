---
type: paper
title: "Theory and Applications of Compressed Sensing"
authors: [Gitta Kutyniok]
year: 2013
venue: "GAMM-Mitteilungen 36(1), 79-101"
arxiv: "1203.3815"
doi: 10.1002/gamm.201310005
summary: A survey of compressed sensing covering sparse signal models, exact and stable recovery by l1 minimization, restricted isometry and coherence conditions, random sensing matrices and recovery algorithms.
review: draft
---

## What it shows

- Section 1.1: the compressed sensing problem of recovering a sparse signal `x` from `y = Ax` with fewer measurements than unknowns. Section 1.3: the basis pursuit program `(P_1)` minimizing the $\ell_1$ norm subject to `y = Ax`.
- Section 1.3: $\ell_1$ minimization substitutes for the combinatorial $\ell_0$ problem because the shape of the $\ell_1$ ball promotes sparsity, and it lists convex optimization, greedy and combinatorial recovery algorithms.
- Section 3.2: the restricted isometry property of order `k` and Theorem 3.4, which states that if `A` satisfies the restricted isometry property of order `2k` with constant `\delta_{2k} < \sqrt{2} - 1`, then the solution of `(P_1)` has error at most a constant depending on `\delta_{2k}` times the $\ell_1$ norm of the best `k`-term approximation error, divided by $\sqrt{k}$.
- Section 4.3: Theorem 4.2 relates the restricted isometry property of a random matrix family to a concentration inequality, and the text after it states that Gaussian and Bernoulli random matrices satisfy the property of order `k` with constant `\delta` when `m` is at least a constant times `\delta^{-2} k \log(n/k)`.

## Limits

The survey gives an introduction and overview rather than new proofs; Theorem 3.4 is stated with a citation to Candès (2008) and Cohen, Dahmen and DeVore (2009), and Theorem 4.2 is stated with a citation to Baraniuk et al. The survey notes that computing the restricted isometry constant is computationally intractable in general and that deterministic constructions of restricted isometry matrices were at the time of writing still limited to a quadratic or near-quadratic number of measurements in the sparsity.
