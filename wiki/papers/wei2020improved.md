---
type: paper
title: "Improved Sample Complexities for Deep Networks and Robust Classification via an All-Layer Margin"
authors: [Colin Wei, Tengyu Ma]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1910.04284"
doi: 10.48550/arXiv.1910.04284
summary: Defines the all-layer margin — the smallest norm of hidden-layer perturbations that makes a classifier misclassify — proves generalization bounds that avoid an exponential dependence on depth, and derives a training algorithm from them.
review: draft
---

## What it shows

- The all-layer margin of an example is the smallest norm of a set of perturbations, one to each hidden layer and scaled by the norm of the layer's input, that makes the classifier misclassify the example (Definition 2.1 and equation 2.2).
- Every classifier with zero training error has population error at most the sum of the per-layer complexities over the square root of the sample size times the root mean square of the inverse all-layer margin, up to low-order terms (Theorem 2.3, a simplified version of Theorem A.2); the bound depends on the average inverse margin rather than the largest, and avoids the exponential dependence on depth of the earlier output-margin bounds for deep networks.
- The same definition extends to adversarially robust classification: the robust test error is bounded by the same expression with the data-dependent quantities replaced by their worst-case values in the adversarial neighbourhood of the example (Theorem 4.1).
- All-layer margin optimization (AMO), which finds the per-example perturbations by gradient ascent on a Lagrange-multiplier objective and updates the parameters against the perturbed loss, lowers the validation error of WideResNet models on CIFAR-10 and CIFAR-100 against standard training, with or without data augmentation and with 20% random labels, and lowers the robust error under a 50-step PGD attack against adversarial training (Table 1 and Table 2).

## Limits

- The bounds assume each layer's covering number scales polynomially in its operator norm, and the simplified version of the bound is stated for a particular definition of the margin; the general version (Theorem A.2) allows more general per-layer perturbations.
- The AMO algorithm is motivated by the bound but not derived from it as an algorithm with a guarantee: the perturbations are found by a fixed number of gradient ascent steps, and the theorem's conditions are not verified in the experiments.
- The empirical gains are measured on WideResNet models on CIFAR-10 and CIFAR-100; the paper does not test other architectures.