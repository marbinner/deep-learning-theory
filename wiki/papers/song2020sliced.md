---
type: paper
title: "Sliced Score Matching: A Scalable Approach to Density and Score Estimation"
authors: [Yang Song, Sahaj Garg, Jiaxin Shi, Stefano Ermon]
year: 2019
venue: "Conference on Uncertainty in Artificial Intelligence (UAI), 2019"
arxiv: "1905.07088"
summary: "Replaces the trace of the score Jacobian in score matching by an average over random projections, proves the objective is the projected Fisher divergence up to a constant, and proves consistency."
review: draft
---

## What it shows

- Score matching minimizes the Fisher divergence between the data distribution and the model, whose dependence on the data score is removed by integration by parts, at the cost of the trace of the model score's Jacobian (Section 2.1).
- **Sliced score matching** projects the model score and the data score onto random directions and compares their average squared difference, which needs no trace of the Jacobian but does need the second moment of the projection vectors to be positive definite (Section 3.1).
- **Theorem 1** states that the projected Fisher divergence equals the sliced objective plus a constant with respect to the parameters, under regularity conditions that the paper says are the same as in the original score matching theorem, together with the conditions on the projection vectors (Section 3.1; Appendix B.2).
- The objective applies to an arbitrary vector-valued score network, which need not be the gradient of a scalar function (Section 3.2 and footnote 1).
- **Theorem 2** proves consistency of the sliced estimator as the sample size grows, for any number of projections, under a compact parameter space, a well-specified and identifiable model, positive densities, Lipschitz conditions and bounded projection moments (Section 4.1; Appendix B.3).
- **Theorem 3** gives asymptotic normality for Rademacher projections, with a variance that falls as the number of projections grows (Section 4.2).
- The paper connects the objective to noise contrastive estimation and to Hutchinson's trace estimator, and reports experiments on density and score estimation (Sections 4.3 and 6).

## Limits

- The consistency and asymptotic normality results assume the model family is well specified and identifiable and the parameter space is compact; they do not say what happens under misspecification (Section 4.1 and Appendix B).
- The sliced objective estimates the trace with random projections, so it has a variance that the full trace does not, and the paper trades it against computation by choosing the number of projections (Sections 3.1 and 4.2).
- The score network is not required to be a gradient field, so the fitted vector field may not be the score of any density (Section 3.2, footnote 1).
- The experiments are on density and score estimation at the sizes the paper reports; they do not establish the behaviour of the estimator in every dimension (Section 6).