---
type: paper
title: "Stability and Generalization"
authors: [Olivier Bousquet, André Elisseeff]
year: 2002
venue: "Journal of Machine Learning Research 2:499-526"
url: "https://www.jmlr.org/papers/v2/bousquet02a.html"
summary: Defines several notions of stability of a learning algorithm, proves that uniform stability bounds the generalization error, and shows that regularization in a Hilbert space is uniformly stable.
review: draft
---

## What it shows

- Three notions of stability in Section 3: hypothesis stability, pointwise hypothesis stability and error stability, then uniform stability, Definition 6, the strongest of them; the paper says uniform stability implies hypothesis stability, which implies error stability.
- Theorem 12: for an algorithm with uniform stability parameter equal to a number that falls as one over the number of examples, and a loss in a bounded interval, the risk exceeds the empirical risk by twice the stability parameter plus a term of order the square root of the logarithm of the confidence divided by the number of examples, with probability at least one minus the confidence; with the leave-one-out error in place of the empirical one the coefficient of the stability parameter is one.
- Theorem 22: an algorithm that minimizes the average loss plus the regularization strength times the squared norm in a reproducing kernel Hilbert space has uniform stability of order the square of the Lipschitz constant of the loss times the maximum kernel value divided by the regularization strength and the number of examples.
- Examples 1 to 3 apply that bound to support vector regression, soft-margin support vector classification and regularized least squares.
- Section 5.2.3, "Regularization by the Relative Entropy", treats Kullback-Leibler regularization by the same method.

## Limits

- The high-probability bounds need a uniform stability parameter that falls as one over the number of examples; the paper says so, and the regularization examples are what provide it.
- The bounds are stated for a bounded loss.
- The classification case is treated through a clipped, real-valued output and a modified loss; the paper notes that with the 0-1 loss uniform stability can only be zero or one.
- The examples cover support vector machines without the bias term, and the paper says whether the bias can be included remains open.