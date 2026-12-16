---
type: paper
title: "Learning Models with Uniform Performance via Distributionally Robust Optimization"
authors: [John C. Duchi, Hongseok Namkoong]
year: 2021
venue: "The Annals of Statistics 49(3):1378-1406"
arxiv: "1810.08750"
doi: "10.1214/20-AOS2004"
summary: Develops distributionally robust optimization over f-divergence balls, proves a dual tail-risk representation, and gives finite-sample upper and lower bounds and asymptotic normality.
review: draft
---

## What it shows

- Formulates the distributionally robust estimator as minimizing the worst expected loss over distributions `Q` with `D_f(Q || P_0) <= rho`, and gives the dual formulation with two scalar dual variables `lambda >= 0` and `eta in R` (Section 2, Equations (1)-(4), Proposition 1).
- Studies the Cressie-Read family of f-divergences parameterized by `k`, including the Kullback-Leibler divergence, empirical likelihood and the scaled chi-squared divergence at `k = 2` as special cases (Section 2, Equation (6)).
- Proves that for `k in (1, infinity)` the Cressie-Read worst-case risk equals the infimum over a threshold `eta` of `eta` plus `c_k(rho)` times the `L^{k_star}` norm of the positive part of `ell(theta; X) - eta`, giving the tail-performance interpretation and explaining the dependence on the growth of `f` (Lemma 1, Equation (8)).
- Proves finite-sample upper bounds with rate `O_P(n^{-1/(k_star or 2)} log n)` for the empirical minimizer when the loss is bounded in `[0, M]`, `k in (1, infinity)` and the loss class has suitable covering numbers (Section 4). Proves minimax lower bounds for estimating the robust risk value at a fixed parameter (Theorem 3, Section 5.1), and lower bounds for optimizing the robust objective for the linear loss `ell(theta; x) = theta x` with `theta in [-M, M]` and `X in [-1, 1]` (Theorem 6 and Proposition 8, Section 5.2).
- Shows consistency and asymptotic normality of the estimator under regularity conditions on the risk and the data distribution (Section 6).
- Reports experiments on subpopulation shifts, fine-grained recognition and tail performance where the distributionally robust estimator improves tail performance at moderate average cost (Section 3).

## Limits

- The finite-sample guarantees of Section 4 assume a bounded loss `ell in [0, M]`, Cressie-Read `k in (1, infinity)` and covering numbers for the loss class; they do not require convexity or a finite-dimensional parametrisation. Consistency in Section 6 assumes a closed convex loss and coercive risk, and the paper notes that convexity can be replaced by a Glivenko-Cantelli property; asymptotic normality assumes a smooth finite-dimensional parametrisation. The bounds therefore do not automatically cover overparameterized neural networks trained by stochastic gradient descent.
- The ambiguity set is an f-divergence ball around a reference distribution, so its members are absolutely continuous with respect to that reference distribution (when the divergence is finite), unlike the group-mixture ambiguity set of the group DRO paper or an MMD ball.
- The finite-sample rates depend on the growth exponent of the divergence function; the paper shows that slower growth gives slower worst-case convergence rates, so robustness over larger f-divergence balls has a statistical cost.
- The choice of divergence and radius is left to the modeler, and the paper notes that a general characterization of the right choices is an open question and offers validation-based heuristics.
