---
type: paper
title: "SAGA: A Fast Incremental Gradient Method With Support for Non-Strongly Convex Composite Objectives"
authors: [Aaron Defazio, Francis Bach, Simon Lacoste-Julien]
year: 2014
venue: "Advances in Neural Information Processing Systems 27 (NIPS 2014)"
arxiv: "1407.0202"
summary: Introduces SAGA, an incremental gradient method for finite sums that stores one past gradient per term and attains linear convergence on strongly convex problems and an inverse-step rate on convex ones.
review: draft
---

## What it shows

- Introduces SAGA, an unbiased incremental gradient method for a finite sum that stores one past gradient per term and also supports a proximal composite objective (Section 2, Equations (1) to (3)).
- In the strongly convex case, with each per-example loss strongly convex and having a Lipschitz gradient, the source chooses a step size and a Lyapunov function that give a geometric contraction of the expected squared distance to the minimizer (Section 2; Section 5, Theorem 1 and Corollary 1).
- When strong convexity holds only on average, the source states a slower geometric rate, and in the non-strongly convex case an $O(n/k)$ suboptimality bound for the average iterate (Section 2).
- Compares SAGA with SAG, SDCA, SVRG and Finito, and reports experiments on MNIST, COVTYPE, IJCNN1 and MILLIONSONG (Sections 3 and 6).

## Limits

- The theory assumes each per-example loss is convex and has a Lipschitz gradient, and for the best rate that each per-example loss is itself strongly convex; the paper notes that strong convexity can instead be supplied by an explicit quadratic regulariser (Section 2 and Section 4).
- SAGA stores a table of gradients of length $n$, whereas SVRG stores a single average gradient; the paper notes that for neural networks the storage of gradients is generally more expensive than the additional backpropagations, though this is computer architecture dependent (Section 3).
- The experiments are on convex classification and least-squares problems, not neural networks (Section 6).
