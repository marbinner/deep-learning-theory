---
type: paper
title: "Precise Error Analysis of Regularized M-Estimators in High Dimensions"
authors: [Christos Thrampoulidis, Ehsan Abbasi, Babak Hassibi]
year: 2018
venue: "IEEE Transactions on Information Theory 64(8), 5592–5628"
arxiv: "1601.06233"
summary: Derives the exact asymptotic squared error of convex regularized M-estimators with Gaussian design and proportional dimensions from a four-variable scalar optimization.
review: draft
---

## What it shows

- Considers a regularized M-estimator of an unknown signal from noisy linear observations with i.i.d. Gaussian measurement matrix, in the proportional regime where the number of measurements grows in proportion to the signal dimension.
- Expresses the limit of the normalized squared error as the square of the minimizer of a convex-concave scalar optimization (the scalar performance optimization, Theorem 3.1), which involves two summary functions of the expected Moreau envelopes of the loss and regularizer.
- Specializes the theorem to separable losses and regularizers (Theorem 4.1), identifying the expected Moreau envelope as a central summary quantity and including non-smooth losses such as the $\ell_1$ loss and non-Gaussian noise.
- Gives the convex Gaussian min-max theorem as the main tool of the proof (Theorem 6.1 and Corollary 6.1).

## Limits

The measurement matrix and auxiliary comparison vectors are Gaussian; the proof requires convexity of the loss and regularizer, the limit summary functionals to satisfy the continuity and growth conditions of Assumption 2, and the scalar optimization to have a unique minimizer. The theorem gives an asymptotic limit and no finite-sample rate.
