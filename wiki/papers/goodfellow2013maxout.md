---
type: paper
title: "Maxout Networks"
authors: [Ian J. Goodfellow, David Warde-Farley, Mehdi Mirza, Aaron Courville, Yoshua Bengio]
year: 2013
venue: "Proceedings of the 30th International Conference on Machine Learning, PMLR 28(3):1319-1327"
arxiv: "1302.4389"
summary: Introduces the maxout activation, the maximum over k affine functions of the input, designed for use with dropout, and proves that a maxout network with two hidden units is a universal approximator.
review: draft
---

## What it shows

- Defines a maxout hidden layer: each unit takes the maximum over $k$ affine functions of its input, whose weights and biases are learned, so the unit learns its own piecewise linear activation function (Section 3).
- Proves that a maxout network with two maxout hidden units can approximate any continuous function arbitrarily well on a compact domain, provided each unit may have arbitrarily many affine components (Theorem 4.3, from Propositions 4.1 and 4.2).
- Reports state-of-the-art test errors on four tasks — 0.45% on MNIST, 11.68% on CIFAR-10, 38.57% on CIFAR-100 and 2.47% on SVHN — and, on permutation-invariant MNIST, 0.94%, the best result the paper knows of that does not use unsupervised pretraining (Section 5).
- Reports that dropout's approximate model averaging by dividing the weights by two is more accurate for maxout than for hyperbolic tangent units, and that maxout optimizes better than max-pooled rectifiers when trained with dropout, including a 5.1% training error against 7.3% on SVHN (Sections 7 and 8).

## Limits

The universal approximation theorem needs two hidden units and arbitrarily many affine components per unit, so it says nothing about a network whose units have a fixed finite number of affine components. The comparison with rectifiers is a cross-validation on CIFAR-10 with the paper's preprocessing and model sizes, and the evidence that maxout is easier to optimize than pooled rectifiers is measured in the paper's own dropout experiments on MNIST and SVHN, not proved.
