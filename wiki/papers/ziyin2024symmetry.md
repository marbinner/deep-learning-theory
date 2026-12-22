---
type: paper
title: "Symmetry Induces Structure and Constraint of Learning"
authors: [Liu Ziyin]
year: 2024
venue: "International Conference on Machine Learning (ICML) 2024"
arxiv: "2309.16932"
summary: "Shows that a loss with a reflection symmetry favours the parameters that the reflection fixes when weight decay or gradient noise is large."
review: draft
---

## What it shows

- Theorem 1, for a loss of single examples that is unchanged by the reflections of a mirror symmetry: the gradient at a symmetric point has no part across the symmetric set, the Hessian there splits into directions along and across the set, and if the weight decay is strong enough, every minimum is symmetric.
- Section 2.4, from the linearized dynamics: gradient descent leaves the symmetric set at an exponential rate given by the most negative curvature across it. Weight decay shifts all these curvatures by its strength, and gradient descent is attracted to the symmetric set if and only if the shifted smallest one is positive.
- Section 2.4 also gives a condition on the learning rate under which the noise of SGD attracts to the set where gradient descent would leave it.
- Rescaling, rotation and exchange symmetries are treated as instances. They lead to sparsity, low rank and equal units (abstract).

## Limits

- The argument on the dynamics linearizes the update around one symmetric point. It gives no bound for starts at a given distance and does not follow a whole training path.
- The symmetry has to hold for the loss of every single example.
