---
type: paper
title: "Train faster, generalize better: Stability of stochastic gradient descent"
authors: [Moritz Hardt, Benjamin Recht, Yoram Singer]
year: 2016
venue: "Proceedings of the 33rd International Conference on Machine Learning, PMLR 48:1225-1234"
arxiv: "1509.01240"
url: "https://proceedings.mlr.press/v48/hardt16.html"
summary: Proves that stochastic gradient descent is uniformly stable when its steps and their number are small, so that short training bounds its generalization error.
review: draft
---

## What it shows

- Uniform stability, Definition 2.1, for a possibly randomized algorithm: for two samples that differ in one example, the loss of the output differs by at most the stability parameter in expectation over the algorithm's randomness, uniformly over the example at which the loss is measured.
- Theorem 2.2: an algorithm with stability parameter at most epsilon has expected generalization gap at most epsilon, whatever the data distribution, the loss and the model; the proof follows Lemma 7 of [[bousquet2002stability]].
- Theorem 3.8: for a convex loss that is Lipschitz and has a Lipschitz gradient, and step sizes at most two over the smoothness constant, stochastic gradient descent after a number of steps is uniformly stable with a parameter proportional to the sum of the step sizes divided by the number of examples.
- Theorem 3.9: for a strongly convex loss with a Lipschitz gradient, projected stochastic gradient descent with a constant step size is uniformly stable with a parameter proportional to the reciprocal of the strong convexity constant times the number of examples, whatever the number of steps.
- Theorem 3.10: the same for a step size that is the reciprocal of the strong convexity constant times the step number.
- Theorem 3.12: for a non-convex loss with values in the unit interval that is Lipschitz and has a Lipschitz gradient, and step sizes that decay as a constant over the step number, the stability parameter grows with the number of steps as a power below one and falls with the number of examples; the paper reads this as allowing the number of steps to grow as a small power of the number of examples while the bound still vanishes.
- Section 4: weight decay, gradient clipping, dropout, projections and model averaging each improve one of the stability bounds.
- Section 6: experiments on CIFAR-10, MNIST, ImageNet and Penn Treebank measure the distance between the parameters of two models trained on samples that differ in one example, and the generalization error, against the number of steps and the step size.

## Limits

- Every bound is in expectation over the sample and the algorithm; Section 7 says high-probability bounds would need a stability parameter of order one over the number of examples and are left open.
- The non-convex bound requires the step sizes to decay and the loss to be Lipschitz with a Lipschitz gradient; the paper says gradient descent is not uniformly stable in the non-convex case, because it lacks the "burn-in" period of stochastic gradient descent.
- The experiments measure the parameter distance as a stronger proxy for stability, and the paper reports that the observed growth is sub-linear where the theory gives an exponential bound, so the bounds are pessimistic.