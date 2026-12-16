---
type: paper
title: "Domain Adaptation: Learning Bounds and Algorithms"
authors: [Yishay Mansour, Mehryar Mohri, Afshin Rostamizadeh]
year: 2009
venue: "COLT 2009 (22nd Annual Conference on Learning Theory)"
arxiv: "0902.3430"
summary: Introduces the discrepancy distance between source and target distributions, estimates it by Rademacher complexity, proves domain-adaptation bounds for general losses, and studies discrepancy minimization.
review: draft
---

## What it shows

- Section 3 recalls the `d_A` distance and Definition 4 introduces the discrepancy distance `disc_L(Q_1, Q_2) = max_{h, h' in H} |L_{Q_1}(h', h) - L_{Q_2}(h', h)|` for a loss `L`; for the 0-1 loss it coincides with the `d_A` distance for `A = H Delta H`.
- Section 3, Proposition 2 and Corollaries 5-7 bound the discrepancy between a distribution and its empirical version, and between two distributions using their empirical versions, by Rademacher complexities and finite-sample terms when the loss (or the hypotheses for the square loss) is bounded.
- Section 4.1, Theorem 8: if the loss is symmetric and obeys the triangle inequality, the target error of any hypothesis is bounded by the target error of the best target hypothesis, its source error against the best source hypothesis, the discrepancy distance, and the smaller of two errors between the best hypotheses of the two domains.
- Section 4.2, Theorem 11: under the section's assumptions that the hypothesis class contains the target labeling function and that the loss is convex in each argument, for a regularization algorithm in a reproducing kernel Hilbert space with a positive-definite bounded kernel and an admissible loss, the pointwise loss difference between the source-trained and target-trained hypotheses is bounded by a square root of the empirical discrepancy over the regularization parameter when the labeling functions agree on the source sample.
- Section 5 gives algorithms that minimize the empirical discrepancy: a linear program for the 0-1 loss, a linear-time algorithm in one dimension, and a semidefinite program for the square loss with bounded linear hypotheses.
- Section 6 reports preliminary experiments with shifted Gaussians and ridge regression.

## Limits

- Theorem 8 assumes a symmetric loss obeying the triangle inequality; the pointwise guarantee of Theorem 11 additionally assumes that the hypothesis class contains the target labeling function, that the loss is convex in each argument, a positive-definite bounded kernel, an admissible loss, and agreement of the labeling functions on the source sample.
- The experimental section is preliminary and tests the discrepancy-minimization algorithms on synthetic shifted Gaussians rather than on benchmark datasets (Section 6).
