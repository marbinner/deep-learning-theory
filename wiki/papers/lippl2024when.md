---
type: paper
title: "When does compositional structure yield compositional generalization? A kernel theory"
authors: [Samuel Lippl, Kim Stachenfeld]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2405.16391"
doi:
summary: "Shows that compositionally structured kernel models are restricted to conjunction-wise additive functions, and identifies memorization leak and shortcut bias as failure modes."
review: draft
---

## What it shows

- Defines a compositionally structured representation as one whose kernel depends only on the number of components identical between two inputs (Definition 3.1), and studies kernel models with a linear readout trained by gradient descent from zero initial weights.
- Theorem 4.2: any kernel model with a compositionally structured representation is conjunction-wise additive: for an input representing a tuple of components, its prediction is a sum of functions of the subsets of components for which some training input agrees with it on all components in the subset.
- Consequently, with two components, a test input whose pair was never seen is predicted component-wise additively; tasks not expressible conjunction-wise additively, such as transitive equivalence, cannot be solved by these models (Section 4.3).
- On conjunction-wise additive tasks, two data-dependent failure modes appear: a memorization leak, for which Proposition 5.1 gives the test-set slope of symbolic addition as a function of the single-component salience and the number of rows in the training set; and a shortcut bias on context dependence when context predicts a large part of the training data (Section 5.2).
- Experiments on MNIST and CIFAR-10 with ConvNets, ResNets and Vision Transformers find that their predictions are well described by conjunction-wise additive functions, that the proportional distortion of symbolic addition behaves as predicted, and that the same context shortcut appears (Section 6).

## Limits

The theory concerns kernel models with fixed compositionally structured representations, infinite-width random features, a linear readout and gradient descent from zero initialization. The validation on deep networks is empirical and only on tasks that are conjunction-wise additive; the paper does not prove that arbitrary trained networks implement conjunction-wise additive computations. It also shows that structural additivity alone leaves representational geometry and training data statistics to determine whether the correct conjunction-wise function is learned.
