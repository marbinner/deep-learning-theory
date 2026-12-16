---
type: paper
title: "Emergent phases of superposition: from partial to full representation"
authors: [Lihao Guo, Yizhou Liu, Jeff Gore]
year: 2026
arxiv: "2609.36455"
summary: Finds a transition from partial to full representation as width grows in the toy model of superposition, with critical width and loss set by sparsity, firing probabilities and exchangeable correlations.
review: draft
---

## What it shows

- Trains the tied-weight ReLU toy model of superposition on sparse features and finds a continuous phase transition as width grows: below a critical width only part of the features has appreciable representation vectors, and above it every feature is represented (Section 3.1).
- Derives a partial random projection approximation that predicts the critical width grows as the mean number of active features times a logarithmic factor in the number of features, and that the loss scaling changes across the transition (Section 3.2).
- Finds that non-uniform firing probabilities delay the transition and lower the loss, because more frequent features occupy more dimensions (Section 3.3).
- Studies correlated features with an exchangeable activation law: the number of active features is drawn from a distribution and that many features are selected uniformly. Increasing the variance of that number raises the critical width and the loss (Appendix C.2).

## Limits

The paper treats correlations only in exchangeable form, so all features have the same firing probability and pairwise covariance is summarized by the variance of the number of active features (Appendix C.2). Within that family it chooses a Pólya–Eggenberger urn for the distribution of the active count, although the paper notes that the mean and variance do not determine that distribution, and it does not test different higher-order distributions at fixed mean and variance. The authors also list restriction to the linear representation hypothesis, Gaussian crosstalk approximation and moderate non-uniformity as limitations (Section 5).
