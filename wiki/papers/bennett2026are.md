---
type: paper
title: "Are Flat Minima an Illusion?"
authors: [Michael Timothy Bennett]
year: 2026
arxiv: "2605.05209"
summary: Finds raw Hessian trace changes up to 99 times under function-preserving rescaling, and finds no multiplicity-corrected association of raw or relative flatness with held-out accuracy in two cohorts.
review: draft
---

## What it shows

- Rescaling experiments on twelve trained three-layer ReLU multilayer perceptrons apply two function-preserving layer rescalings and change the raw Hessian trace by up to a factor of 99 while preserving every prediction and test accuracy within numerical precision (Section 3, Section 5.1, Appendix F, Table 7).
- Trains two cohorts of 100 networks each on MNIST and Fashion-MNIST with architecture 784 to 64 to 8 to 10, fixed training protocol and only the training seed changed; training uses SGD with batch 64, momentum 0.9, weight decay 0, cross-entropy loss, and interpolation of the child set (Sections 5.2 and Appendix D).
- Compares raw Hessian trace, final-layer relative flatness, a spectral-product margin, parameter L2 norm, and a joint bank completion score against held-out accuracy, with test labels loaded only after training-side measurements were sealed (Section 5.2).
- In the MNIST cohort, oriented Spearman correlations are +0.290 for the joint score (Holm-adjusted p-value 0.004), +0.091 for raw Hessian trace (adjusted p-value 1.000), +0.168 for final-layer relative flatness (adjusted p-value 0.389), +0.504 for spectral-product margin and +0.398 for weight norm (Table 1). In the Fashion-MNIST cohort they are +0.468 for the joint score (adjusted p-value 0.00004), +0.056 for raw Hessian trace (adjusted p-value 1.000), -0.039 for relative flatness (adjusted p-value 1.000), +0.546 for spectral-product margin and +0.361 for weight norm (Table 2).
- A random-label MNIST cohort has association +0.058 with confidence interval from -0.146 to +0.263 and Holm-adjusted p-value 0.567 (Section 5.3).

## Limits

- The cohorts vary only the training seed within one fixed architecture, sample and training protocol; the paper says algorithm-level performance would additionally average over training samples and training randomness.
- The comparison uses 100 networks per cohort, a fixed last-hidden-layer architecture and two image datasets; the paper presents the joint completion score as a task-specific score rather than a general flatness measure.
- The paper does not prove that invariant flatness measures cannot predict generalization; it reports no multiplicity-corrected association for the raw trace and relative flatness in its cohorts and compares them with other measures.
