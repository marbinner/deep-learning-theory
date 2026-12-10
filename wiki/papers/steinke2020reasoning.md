---
type: paper
title: "Reasoning About Generalization via Conditional Mutual Information"
authors: [Thomas Steinke, Lydia Zakynthinou]
year: 2020
venue: "Conference on Learning Theory (COLT 2020)"
arxiv: "2001.09122"
summary: "Introduces conditional mutual information between the output of a learning algorithm and the choice of the training half of a supersample, which implies generalization and is bounded by VC dimension and stability."
review: draft
---

## What it shows

- Defines the conditional mutual information of an algorithm: a supersample of twice as many examples as the sample is drawn, the training set is a uniformly random half of it, and the measure is the information the output carries about which half was used, given the supersample (Definition 1.1).
- Shows that the measure is always at most the sample size times the logarithm of two, in contrast with the unconditional mutual information between the sample and the output, which is unbounded for a proper and consistent learner for thresholds on an infinite domain and for linear regression on continuous data (Section 1.1.1, Section 1.2).
- Derives generalization bounds from a bound on the conditional mutual information for bounded and for unbounded losses, including a bound on the expected squared generalization error and a bound in the realizable case that is quadratically sharper (Theorems 1.2 and 1.3, Theorem 5.5, Theorem 5.7 and Corollary 5.3).
- Bounds the conditional mutual information through other notions: a compression scheme of size k gives at most k times the logarithm of twice the sample size, a class of VC dimension d has an empirical risk minimizer with at most d times the logarithm of the sample size plus two, and differential privacy, concentrated differential privacy, average leave-one-out KL stability and total-variation stability each give at most the sample size times a parameter of the stability notion (Theorems 1.5, 1.6 and 1.7).
- Shows that the measure composes non-adaptively and is preserved by post-processing, which the paper presents as its advantage over loss-based stability notions (Section 3).

## Limits

- The generalization bounds are in expectation, or in probability with a polynomial dependence on the inverse confidence; the paper states that conditional mutual information cannot give a failure probability below its value divided by the sample size, and that high-probability bounds need a different measure (Section 1.3).
- The measure does not compose adaptively, so a sequence of analyses that each depend on the previous outputs is not covered; the paper proposes a universal variant that does (Section 6.1).
- The bound for a class of VC dimension d is proved for one empirical risk minimizer with a consistency property, and the paper notes that not every empirical risk minimizer has bounded conditional mutual information (Section 1.2.2).
