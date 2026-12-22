---
type: paper
title: "Mean-Field Analysis for Learning Subspace-Sparse Polynomials with Gaussian Input"
authors: [Ziang Chen, Rong Ge]
year: 2024
venue: "arXiv preprint"
arxiv: "2402.08948"
summary: "Gives a condition on a polynomial of a few input directions without which a two-layer network in the mean-field limit cannot learn it in a time that does not depend on the dimension, and shows that a slightly stronger condition suffices."
review: draft
---

## What it shows

The inputs are standard Gaussian and the target is a polynomial of the projection of the input onto a subspace of fixed dimension. The network has two layers and follows the mean-field dynamics of one-pass stochastic gradient descent.

- **Theorem 3.4, a necessary condition.** Suppose that some directions of the subspace have no correlation with the target that the activation can see while the weights on them are zero. The authors call this the reflective property. If the target depends on these directions, then for every fixed time the risk stays above a positive number that does not depend on the dimension, once the dimension is large.
- **Theorem 4.3, a condition that is almost the converse.** If the weights leave every proper subspace in the first orders of a certain flow, a training scheme with two stages, repeated runs of the first and another activation in the second makes the risk fall exponentially, at a rate that does not depend on the dimension.

## Limits

- Theorem 3.4 is about times that do not grow with the dimension. The authors point out that longer training can succeed (Section 3).
- The second theorem is for their training scheme and not for plain gradient descent.
