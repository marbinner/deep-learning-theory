---
type: paper
title: "Limitations of the Empirical Fisher Approximation for Natural Gradient Descent"
authors: [Frederik Kunstner, Lukas Balles, Philipp Hennig]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.12558"
summary: Argues that the empirical Fisher, the sum of outer products of per-example gradients at the observed labels, does not generally capture second-order information, and states when it does approach the Fisher.
review: draft
---

## What it shows

- Defines the Fisher information matrix, Equation (4), gives its form for a conditional model with the empirical input distribution, Equation (6), and distinguishes it from the empirical Fisher, the sum of outer products of the gradients of the log likelihood at the observed labels, Equation (7) (Section 3.1–3.2).
- States that the empirical Fisher is not a Monte Carlo estimate of the Fisher, because the labels are drawn from the data distribution and not from the model, and that how close it is depends on how close the model is to the data-generating distribution (Section 3.2).
- Reviews the generalized Gauss–Newton matrix and proves that for an exponential family with natural parameters given by the model output, the Fisher coincides with the generalized Gauss–Newton matrix (Proposition 1, Section 3.4).
- Proves that the generalized Gauss–Newton matrix approximates the Hessian with an error bounded by the residuals, and that the approximation is exact when the data is perfectly fit (Proposition 2, Section 3.4).
- Shows that the empirical Fisher approaches the Fisher at the minimum as the number of samples grows only if the model is realizable and the maximum-likelihood estimate is consistent, and argues that these conditions are unlikely in overparameterized networks (Section 4.2).
- Reports on linear regression and classification that preconditioning with the empirical Fisher can point almost opposite to the natural gradient, and that its scaling can require a step size tuned to the starting point (Section 4.3, Figures 1 and 3).
- Interprets the empirical Fisher as the non-central second moment of the stochastic gradient, so that preconditioning with it adapts to gradient noise rather than to curvature (Section 5).

## Versions

The note follows the arXiv version, arXiv:1905.12558 (v3, 8 June 2020), in its title and author list: the arXiv record lists Frederik Kunstner, Lukas Balles and Philipp Hennig, in that order, and the `quote` blocks of notes that cite this paper are checked against the arXiv text. The NeurIPS 2019 proceedings page, whose venue this note names, lists the authors in a different order, Frederik Kunstner, Philipp Hennig and Lukas Balles; the three authors are the same in both records.

## Limits

- The analysis is deterministic and full-batch; the paper says so explicitly, to isolate the adaptation to curvature from the noise of stochastic optimization.
- The counterexamples are deliberately simple linear and logistic problems, and the experiments are on small datasets, so the paper does not measure how large the effect is in a deep network.
- The paper criticizes the empirical Fisher but does not propose a new optimizer; the variance-adaptation reading is presented as a direction for future work, not as a tested method.
