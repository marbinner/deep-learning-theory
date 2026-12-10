---
type: paper
title: "The role of regularization in classification of high-dimensional noisy Gaussian mixture"
authors: [Francesca Mignacco, Florent Krzakala, Yue M. Lu, Lenka Zdeborová]
year: 2020
venue: "International Conference on Machine Learning (ICML) 2020"
arxiv: "2002.11544"
summary: Proves closed-form asymptotics for ridge-regularized convex classifiers on a high-dimensional two-cluster Gaussian mixture, and computes the Bayes-optimal error.
review: draft
---

## What it shows

- Studies the two-cluster Gaussian mixture in `d` dimensions, with centroids at `\pm v^*/\sqrt{d}` and isotropic noise of variance `\Delta`, in the limit where `n, d \to \infty` with `\alpha = n/d` fixed; the two clusters have fractions `\rho` and `1-\rho` (Section I, Eq. (1)).
- Proves, by Gordon's minimax inequalities, that the length and overlap of the ridge-regularized empirical risk minimizer with a convex loss converge to the unique fixed point of a system of scalar equations, and that the generalization error converges to an explicit function of that fixed point (Theorems 1 and 2, Section II.1).
- Derives the Bayes-optimal error for arbitrary cluster sizes, as the error of the posterior rule, and shows that a Hebbian plug-in estimator with an optimally chosen bias reaches it (Section II.2, Eq. (19), Appendix B).
- Proves a sharp transition `\alpha^*` below which the training data are linearly separable and the minimum training loss at `\lambda = 0` is zero (Proposition 2, Section II.3).
- Evaluates the formulas: at small regularization the generalization error has the interpolation peak, at `\alpha = 1` for the square loss and at `\alpha^*` for the logistic and hinge losses, and the peak disappears as the ridge penalty grows (Section IV, Figure 2).
- Reports that in the symmetric case `\rho = 1/2` the optimal ridge penalty diverges and the error of every loss with a finite second derivative at the origin reaches the Bayes-optimal one, whereas for `\rho \ne 1/2` a finite penalty leaves a gap to it (Section IV, Figures 1 and 4, Appendix E).

## Limits

- The analysis is of the two-cluster mixture only; the multiclass case is not treated.
- The classifier is linear, and the results are about the minimizer of a convex objective, not about the iterates of an optimizer or about a network with hidden units.
- The error formulas are asymptotic in $d$ at fixed `\alpha`; the paper checks them against simulations at finite $d$ but proves nothing at finite size.
- The statement that the optimal penalty diverges at `\rho = 1/2` is argued analytically in Appendix E for losses with a finite second derivative at the origin, and checked numerically.
