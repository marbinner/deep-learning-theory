---
type: paper
title: "What does guidance do? A fine-grained analysis in a simple setting"
authors: [Muthu Chidambaram, Khashayar Gatmiry, Sitan Chen, Holden Lee, Jianfeng Lu]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2409.13074"
summary: Analyzes guided probability-flow dynamics for compactly supported and equal-variance Gaussian mixtures, proving concentration at the edge of the guided support and showing that score error at large guidance drives samples off the support.
review: draft
---

## What it shows

- For two separated compactly supported component distributions, proves that with high probability the guided probability-flow ODE produces samples in a thin interval at the outer edge of the guided component support as guidance grows (Theorem 4, with Theorem 1 informal).
- For the equal-variance one-dimensional Gaussian mixture of unit-variance components at plus and minus one, guided toward the positive component, proves that for large enough guidance the output is positive with probability exponentially close to one and exceeds a value of order the square root of the guidance strength with probability asymptotically close to one, so most mass moves to large positive values (Theorem 5).
- Shows with a perturbation example that any nonzero level of score estimation error can push the guided trajectory outside the support at sufficiently large guidance (Theorem 6).
- Reports synthetic, MNIST and ImageNet experiments that illustrate edge concentration and proposes a heuristic for choosing guidance strength from the trajectory (Section 6).

## Limits

The two components have equal weight and equal variance (one in the Gaussian theorem), and the conditioning isolates one component rather than placing several modes inside a single conditioning class; the analysis therefore does not compare modes of different widths. Theorems 4 and 5 have threshold conditions on the guidance strength and constants hidden in the bounds, and the experiments use a heuristic guidance rule rather than an estimator of mode masses.
