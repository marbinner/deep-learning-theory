---
type: paper
title: "Estimating Dimensionality of Neural Representations from Finite Samples"
authors: [Chanwoo Chun, Abdulkadir Canatar, SueYeon Chung, Daniel Lee]
year: 2025
venue: "ICLR 2026"
arxiv: "2509.26560"
summary: Derives a bias-corrected estimator of the participation ratio of a representation's covariance that is insensitive to the sample sizes, and shows the naive estimate is bounded by them like resistances in parallel.
review: draft
---

## What it shows

- The participation ratio of the eigenvalues of a representation's covariance is a soft count of its effectively non-zero eigenvalues: it moves little when an extra small eigenvalue is added, and it lower-bounds the rank (Section 2.2).
- Under the assumptions that the norms of the rows and columns of the population activation matrix are uniform and centered and that the sample sizes and the true dimensionality are large, the naive estimate of the participation ratio from a finite sample obeys, under its assumptions, an approximate harmonic law: its inverse expectation is approximately the sum of the inverses of the number of stimuli, the number of neurons and the true participation ratio, "much like the law of parallel resistance" (Section 3.1).
- Averaging the numerator and denominator of the participation ratio over indices that are mutually distinct gives an estimator whose bias from finite row and column samples is corrected, and whose residual bias comes only from taking the ratio of two unbiased estimators (Section 4).
- On a noisy linear model with known true dimensionality $d = 50$, the corrected estimator recovers it across wide ranges of finite sample sizes where the naive estimator does not (Section 4.3, Figure 1).
- On four neural recording datasets (mouse V1, macaque V4 and IT, human IT fMRI) the corrected estimator is the least sensitive to the numbers of samples and neurons (Section 4.4, Figure 2).
- On hidden layers of a Llama3 model over FLORES+ sentences, the naive estimator significantly underestimates the dimensionality while preserving the profile across layers, and the corrected estimator shows that the dimensionality of the representations rises towards the mid-layers and falls again, a profile previously reported for other models (Section 4.5, Figure 3).
- A weighted version of the estimator measures local dimensionality around a point, resistant to noise unlike TwoNN (Section 5).

## Limits

- The scaling law of the naive estimator is stated in Section 3.1 under the assumptions that the norms of the rows and columns are uniform and centered and that the sample sizes and the true dimensionality are large, and derived in Appendix B, where the derivation drops the centering and assumes the true participation ratio large and its inverse expectation close to the inverse of the true ratio; centering is a condition of the scaling law of Section 3.1 and of the estimator of Section 4, not of the derivation in Appendix B. The assumptions hold exactly for a stated example generative process and approximately elsewhere (Section 3.1, Appendix B).
- The ratio of unbiased estimators introduces a small residual bias that the paper says cannot be removed straightforwardly (Section 4, Appendix D).
- The brain-data comparisons measure sensitivity to sample size, not correctness: the true dimensionality is unknown there and the estimators converge to different plateau values (Section 4.4).