---
type: paper
title: "Linear Estimating Equations for Exponential Families with Application to Gaussian Linear Concentration Models"
authors: [Peter G. M. Forbes, Steffen Lauritzen]
year: 2015
venue: "Linear Algebra and its Applications, 473:261–283"
arxiv: "1311.0662"
doi: 10.1016/j.laa.2014.08.015
summary: "Shows that score matching for an exponential family solves linear estimating equations, is consistent and asymptotically normal, and equals maximum likelihood for Gaussian concentration models closed under the Jordan product."
review: draft
---

## What it shows

- The score matching estimator introduced by [[hyvarinen2005estimation]] is the minimizer of the score matching scoring rule, and for an exponential family its estimating equations are linear in the parameters, with a closed-form solution when the relevant matrix is invertible (Section 3, Eqs. (7)–(8)).
- For an exponential family satisfying the regularity conditions, the estimator is consistent (Proposition 1) and asymptotically normal (Proposition 2), although not necessarily efficient (Section 3).
- Gaussian linear concentration models are an exponential family: zero-mean Gaussians whose concentration matrix lies in a linear space of symmetric matrices. The estimating equation sets the symmetrized product of the concentration matrix with the sample second-moment matrix equal to the identity (Section 4, Eq. (13)).
- If the space of concentration matrices is closed under the Jordan product, the score matching estimator equals the maximum likelihood estimator, and both are the inverse of the projected sample second-moment matrix when that matrix is invertible (Section 4.1, Theorem 1).
- Gaussian graphical models, including models with symmetries, are linear concentration models; there the score matching equations are linear, which makes the estimator a fast screening device, and the paper compares it with maximum likelihood on the mathmarks dataset as the sample size grows (Sections 5 and 5.2).

## Limits

- The Gaussian family in the paper has mean zero; the mean is not estimated.
- The exponential-family treatment covers models whose sufficient statistic enters linearly, not deep or otherwise nonlinear score networks.
- The estimator is not invariant under transformations of the input or under a change of base measure, which the paper says requires care in choosing the representation of the data (Section 2.2).
- The estimator is consistent and asymptotically normal but not necessarily efficient; the paper compares it with maximum likelihood rather than claiming equality outside the Jordan case.
- The experiments are on Gaussian graphical models, chiefly the mathmarks dataset, and are not a study of deep generative models.