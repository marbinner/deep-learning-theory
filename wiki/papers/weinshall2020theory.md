---
type: paper
title: "Theory of Curriculum Learning, with Convex Loss Functions"
authors: ["Daphna Weinshall", "Dan Amir"]
year: 2020
venue: "Journal of Machine Learning Research, 21(222):1–19"
arxiv: "1812.03472"
url: "https://jmlr.org/papers/v21/18-751.html"
summary: Defines the ideal difficulty score of an example as its loss under the optimal hypothesis and proves, for linear regression and hinge-loss classification, that the expected convergence rate of SGD decreases with that score.
review: draft
---

## What it shows

- The **ideal difficulty score** (global difficulty) of an example is its loss under the optimal hypothesis (Section 2, Eq. (1)), and the **local difficulty score** is its loss under the current hypothesis (Section 2, the sentence after Eq. (1)).
- For linear regression under a symmetric data distribution, the expected convergence rate of SGD at a training point is monotonically decreasing in the ideal difficulty score, and monotonically increasing in the distance from the current parameters to the optimum when the step size is small enough (Theorem 3.3).
- At a fixed ideal difficulty score, and with a small step size and a condition on the conditional density, the expected convergence rate is monotonically increasing in the local difficulty score (Theorem 3.7). The condition is necessary: for some hypotheses the rate decreases with the local score (Theorem 3.10).
- The same two monotonicity statements are proved for binary classification with the hinge loss: the first for difficulty scores above the threshold $1$ minus the cosine of the angle between the current and the optimal parameters when that cosine is positive, and below that threshold when the cosine is negative; the second when that cosine is non-negative. Both assume a small step size (Theorems 4.3 and 4.5).
- The paper reads the two results as reconciling curriculum learning, which prefers globally easy examples, with hard example mining, which prefers locally hard ones (Section 5).

## Limits

The analysis is for convex problems only: linear regression with the squared loss and binary classification with the hinge loss. The data distribution is assumed symmetric with respect to the sign of the label error at a fixed difficulty score (Eq. (7)), an assumption the appendix relaxes in a Bayesian framework. The paper does not prove that a curriculum improves the final generalization error, and its experiments with deep networks are reported separately in [[weinshall2018curriculum]].
