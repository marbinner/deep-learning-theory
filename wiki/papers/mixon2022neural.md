---
type: paper
title: "Neural collapse with unconstrained features"
authors: [Dustin G. Mixon, Hans Parshall, Jianzong Pi]
year: 2022
venue: "Sampling Theory, Signal Processing, and Data Analysis 20(2)"
arxiv: "2011.11619"
doi: 10.1007/s43670-022-00027-5
summary: Introduces the unconstrained features model with the squared loss; shows empirically that gradient descent from near the origin approaches strong neural collapse, and proves convergence to it from an explicit subspace (their Theorem 3).
review: draft
---

## What it shows

- Proposes the unconstrained features model: the last-layer feature of every training example is a free variable, and training minimizes the squared loss over the features, the last-layer classifier and the bias.
- Defines *strong neural collapse*, an explicit algebraic state of the features, classifier and bias, and proves that every state of strong neural collapse has zero empirical risk and satisfies the four neural-collapse properties (their Lemma 1).
- Shows that the gradient-flow trajectory started in an explicit subspace of the joint feature-and-classifier space stays in it, and converges to a point of strong neural collapse whenever the initial classifier has rank at least one less than the number of classes (their Theorem 3).
- Proves that the empirical risk restricted to that subspace is a function of the classifier's Gram matrix and the bias whose minimizers are exactly the states of strong neural collapse (their Lemma 4).

## Limits

The result concerns the squared loss and free features. It does not model a network that computes its features, and it does not show that gradient descent on a deep network reaches the invariant subspace. The convergence statement for gradient flow assumes an initialization in $S$; the paper's Theorem 2 solves the flow of a modification of the empirical risk, which approximates it where $(H,W)$ is small, and shows that the initial trajectory approximately travels along the subspace, not the full nonlinear flow.
