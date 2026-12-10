---
type: paper
title: "Computational-Statistical Gaps in Gaussian Single-Index Models"
authors: [Alex Damian, Loucas Pillaud-Vivien, Jason D. Lee, Joan Bruna]
year: 2024
venue: "COLT 2024 (extended abstract), PMLR 247:1262"
arxiv: "2403.05529"
summary: "Gives matching statistical-query and low-degree lower bounds and a partial-trace upper bound for recovering the direction of a Gaussian single-index model, and hence a computational-statistical gap when its generative exponent exceeds two."
review: draft
---

## What it shows

A Gaussian single-index model is a distribution on $(x, y) \in \mathbb{R}^d \times \mathbb{R}$ in which the label depends on the input only through the projection $w^\star \cdot x$ onto an unknown unit direction (Definition 1.1). The paper introduces the **generative exponent** $k^\star$ of such a model (Definition 2.4), the first degree at which the conditional Hermite moments of the projection given the label are non-zero, and shows that it governs the sample complexity of recovering the direction.

- Proves that a statistical-query algorithm that asks $q = d^r$ queries needs $n \gtrsim \nu_{k^\star}^{-2} (d/r^2)^{k^\star/2}$ samples, so a polynomial number of queries needs $n \gtrsim d^{k^\star/2}$ (Theorem 3.2; stated informally as Theorem 1.2). The source writes the two orders with `\tilde{\Theta}` and `\gtrsim`.
- Proves a low-degree lower bound: under the low-degree conjecture, no polynomial-time algorithm detects the planted direction from fewer than $d^{k^\star/2}$ samples (Theorem 3.5 and Corollary 3.6, with the conjecture stated as Conjecture 3.4).
- Proves that a partial-trace estimator, applied after a denoising transformation of the labels, recovers the direction to accuracy $\delta$ from $n \gtrsim \nu_{k^\star}^{-2}d^{k^\star/2} + \nu_{k^\star}^{-2}\delta^{-2}d$ samples, up to logarithmic factors, matching the leading term of the lower bound; the version for an unknown law of the projection and the label, and unknown $k^\star$, needs the source condition of Assumption 4.3 (Theorem 4.1 and Corollary 4.4, stated informally as Theorem 1.4).
- Proves that a procedure with no efficiency constraint recovers the direction from $n$ of order $d/(\nu_{k^\star}^2 \delta^2)$, up to logarithmic factors (Theorem 6.1), so the gap between this and the statistical-query bound is polynomial whenever $k^\star > 2$ (Section 6).
- Constructs, for every $k$, a smooth bounded link function whose deterministic single-index model has generative exponent $k$ (Theorem 5.1), and shows that additive Gaussian label noise preserves the exponent (Theorem 5.2).

> [!notation]
> - $k^\star$ — the generative exponent of a single-index model: the first degree at which a conditional Hermite moment is non-zero.
> - $\nu_k$ — the norm, under the distribution of the label, of the $k$-th conditional Hermite moment of the projection given the label.
> - $q$ — the number of statistical queries that an algorithm asks.
> - $r$ — the exponent in the number of queries, $q = d^r$.
> - $\delta$ — the accuracy to which the direction is recovered.

## Limits

- The lower bound is for statistical-query algorithms and, separately, for low-degree polynomials under a conjecture; the paper does not prove that no polynomial-time algorithm recovers the direction below $d^{k^\star/2}$ samples (Section 7).
- The partial-trace algorithm includes power iterations, which are not statistical queries, so the comparison of the upper bound with the statistical-query lower bound is not exact (Section 7).
- The low-degree bound concerns the detection problem, while the paper's main setting is recovery (Section 7).
- The model assumes that the bivariate distribution of the projection and the label is known, except in Corollary 4.4, which needs Assumption 4.3 (Section 1.1 and Section 4).
- The gap is asymptotic and stated under the statistical-query and low-degree frameworks, not for every polynomial-time algorithm (Section 6).
