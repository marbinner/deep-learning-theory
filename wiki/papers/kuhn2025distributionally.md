---
type: paper
title: "Distributionally Robust Optimization."
authors: [Daniel Kuhn, Soroosh Shafiee, Wolfram Wiesemann]
year: 2025
venue: "Acta Numerica 34 (2025), 579-804"
arxiv: "2411.02549"
doi: "10.1017/S0962492924000084"
summary: Survey of distributionally robust optimization covering ambiguity sets, duality, regularization interpretations, and statistical guarantees in a unified framework.
review: draft
---

## What it shows

- Defines the DRO problem as minimizing the worst expected loss over an ambiguity set of probability distributions, and distinguishes DRO from stochastic programming and robust optimization (Section 1, Equation (2)).
- Reviews moment and phi-divergence ambiguity sets. It defines entropy functions, phi-divergences, their dual representation and the phi-divergence ambiguity set (Section 2.2, Definitions 2.4 and 2.5, Proposition 2.6, Equation (15)).
- Develops duality for the worst-case expectation and uses it to derive equivalent reformulations and conservative approximations of DRO problems (Sections 4, 5 and 7).
- Shows that, for a loss with finite first moment `E_P[|ell|] < infinity`, a Pearson chi-squared ambiguity set of radius `r` gives the upper bound `sup E_Q[ell] <= E_P[ell] + sqrt(r) Var_P(ell)^{1/2}` over distributions `Q` within chi-squared divergence `r` of the reference distribution `P` (Theorem 8.2, Section 8.1).
- Proves that for an entropy function `g` that is twice continuously differentiable near 1 with `g(1) = g'(1) = 0` and `g''(1) = 2`, the worst-case expectation over a restricted phi-divergence ball of radius `r` has the leading-order expansion `E_P[ell] + sqrt(r) Var_P(ell)^{1/2} + o(sqrt(r))` for losses bounded almost surely under the reference distribution (Assumption 8.3 and Theorem 8.4).
- Reviews Wasserstein ambiguity sets and their relation to gradient or Lipschitz regularization (Sections 2 and 8) and surveys finite-sample statistical guarantees for DRO estimators (Section 10).

## Limits

- This is a survey: the theorems are collected from the literature it cites rather than newly proved for a particular machine-learning experiment, and the notation is operations-research notation with a decision `x` and uncertain parameter `Z`.
- The variance-regularization expansion is a local asymptotic statement as the radius `r` tends to zero and assumes the entropy function is twice continuously differentiable on a neighborhood of 1 with `g(1) = g'(1) = 0` and `g''(1) = 2`; it does not describe large-radius ambiguity sets or the exact finite-sample behavior of a neural network.
- The survey covers many ambiguity-set families and solution methods but does not settle how to choose the ambiguity set or radius for a given learning problem; it points to the primary papers and applications for such choices.
