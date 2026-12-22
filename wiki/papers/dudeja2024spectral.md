---
type: paper
title: "Spectral Universality in Regularized Linear Regression With Nearly Deterministic Sensing Matrices"
authors: [Rishabh Dudeja, Subhabrata Sen, Yue M. Lu]
year: 2024
venue: "IEEE Transactions on Information Theory 70(11), 7923-7951"
arxiv: "2208.02753"
doi: "10.1109/TIT.2024.3458953"
summary: "Shows that first-order methods for regularized linear regression behave alike in high dimension on all data matrices with the same spectrum, generic singular vectors and random signs of the columns."
review: draft
---

## What it shows

- The data matrix is a fixed matrix times one random sign for each column (Definition 1). The entries can be strongly dependent.
- Theorem 1: two such matrices with the same limit of the spectrum and with generic right singular vectors give the same limits for the iterates of the proximal gradient method, for a fixed number of steps.
- Under strong convexity the same holds for the estimators.

## Limits

- Linear regression, full-batch steps, a fixed number of them, and no rate.
