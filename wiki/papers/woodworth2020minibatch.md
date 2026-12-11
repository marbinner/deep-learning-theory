---
type: paper
title: "Minibatch vs Local SGD for Heterogeneous Distributed Learning"
authors: ["Blake Woodworth", "Kumar Kshitij Patel", "Nathan Srebro"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.04735"
summary: Shows that when the local objectives of the machines differ, local SGD is provably worse than minibatch SGD unless the disagreement is small, and gives a first local-SGD bound that improves on it.
review: draft
---

## What it shows

- Sets up heterogeneous distributed optimization: `M` machines, each with its own data distribution and its own objective, minimizing the average objective with `T` stochastic gradients and `R` communication rounds per machine, so each round has `K=T/R` local steps (Section 2).
- Measures heterogeneity by the average squared norm of the local gradients at the global optimum, and by a stronger bound on the largest deviation of a local gradient from the global one at every point (Section 2, Eq. (4) and Eq. (12)).
- Proves that minibatch SGD and accelerated minibatch SGD obey bounds that do not depend on the heterogeneity at all, under convex or strongly convex local objectives (Section 3, Theorem 1).
- Proves a lower bound for local SGD on convex and strongly convex objectives that grows with the heterogeneity, so that for sufficiently heterogeneous objectives local SGD is worse than minibatch SGD in the worst case, whatever the number of local steps (Section 4, Theorem 2).
- Proves an upper bound for local SGD in terms of the everywhere-bounded heterogeneity, which is the first local-SGD bound that improves on minibatch SGD in a setting that is not exactly homogeneous (Section 4, Theorem 3).
- Reports a binary logistic regression experiment on MNIST in which local SGD is worse than minibatch SGD unless the heterogeneity is very small and the number of local steps large (Section 4 and Figure 1).

## Limits

- The comparison is worst case over convex local objectives, and the paper does not discuss non-convex objectives at all.
- The upper bound that improves on minibatch SGD needs the heterogeneity bounded everywhere, by a constant that is zero exactly when the local objectives coincide; it is not stated in terms of the weaker measure at the optimum (Section 4, after Theorem 3).
- The lower bound is a construction in four dimensions, not a statement about the objectives that training meets in practice; the experiment on MNIST is offered as evidence that the behaviour is not confined to the construction.
