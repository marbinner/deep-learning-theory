---
type: paper
title: "AI4SLT: Empirical Processes in Lean 4 for Formal Statistical Learning Theory"
authors: [Yuanhe Zhang, Jason D. Lee, Fanghui Liu]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026 (accepted)"
arxiv: "2602.02285"
summary: A Lean 4 formalization of empirical-process tools for statistical learning theory, including covering numbers, metric entropy, Dudley's entropy integral for sub-Gaussian processes, and a least-squares application.
review: draft
---

## What it shows

- Defines an epsilon-net and the covering number as the minimal cardinality of an epsilon-net in a pseudo-metric space, and defines the metric entropy as the logarithm of the covering number, with the edge cases handled (Section 3.2).
- States and formalizes Dudley's entropy integral bound for a normalized sub-Gaussian process: the expected supremum over a totally bounded set of diameter at most D is at most 12 times the square root of 2 times the sub-Gaussian parameter times the integral from 0 to D of the square root of the logarithm of the covering number (Theorem 3.8).
- Formalizes the chaining proof of Dudley's bound through dyadic nets, a telescoping decomposition of the process along the chain, a finite maximum bound at each scale, and two limit arguments that pass from finite nets to a countable dense set and then to the uncountable set by path continuity (Section 3.2 and Appendix B).
- Bounds the covering number of a Euclidean ball of radius R in dimension d by the d-th power of one plus twice R over the radius of the cover (Theorem 4.4), and uses it in a least-squares application (Section 4).
- Gives a table of the names of the key formalized results, each with the textbook result it follows (Appendix A).

## Limits

The paper is a formalization paper, not a textbook: it states the classical results with the measurability, integrability and topological hypotheses made explicit, and its applications are to least squares and l1-constrained regression, not to neural networks. Its Dudley bound is for a sub-Gaussian process on a totally bounded pseudo-metric space, and it does not state a high-probability form of the bound. The constants are those of its formal statement, 12 times the square root of 2, and it does not claim that they are the smallest possible.
