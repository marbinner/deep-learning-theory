---
type: paper
title: "The Heavy-Tail Phenomenon in SGD"
authors: [Mert Gürbüzbalaban, Umut Şimşekli, Lingjiong Zhu]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021)"
arxiv: "2006.04740"
summary: Proves that the iterates of constant-step-size SGD on linear regression converge to a heavy-tailed stationary distribution whose tail index is set by the step size, the batch size, the dimension and the curvature.
review: draft
---

## What it shows

- Models minibatch SGD on linear regression as an affine random recursion whose multiplicative term is the identity minus the learning rate over the batch size times the sum of the outer products of the inputs in the batch, and proves that the iterates converge in distribution to a unique stationary solution whose tail is a power law with a tail index. See [[SGD iterates on linear regression converge to a heavy-tailed stationary distribution]].
- The tail index is the unique positive value at which a growth function of the recursion equals one, that function being the rate of the moment of a given order of the product of the random matrices; it is therefore a property of the recursion and not of the noise alone.
- With isotropic Gaussian inputs the tail index increases with the batch size and decreases with the step size, the input variance and the dimension, provided the tail index is at least one. See [[The tail index of the SGD stationary distribution rises with the batch size and falls with the step size and curvature]].
- Gives the critical step size, twice the batch size over the variance of the inputs times the dimension plus the batch size plus one: below it the tail index exceeds two and the variance of the iterates is finite, at it the index is two, and above it the index lies below two and the variance is infinite, as long as convergence still holds.
- Bounds the moments of order below the tail index and gives the rate of convergence to the stationary distribution in the Wasserstein metric.
- Reports that heavy tails appear in the iterates of fully connected networks on MNIST and CIFAR-10 and of an 11-layer VGG on CIFAR-10, with the tail index correlating with the ratio of step size to batch size in most layers, and that RMSProp and SVRG do not produce heavy-tailed iterates in the synthetic linear regression.

## Limits

- The theorems are for one-pass SGD on a quadratic objective, that is, linear regression; the paper's arguments for networks are experimental.
- The results are for a constant step size and a fixed batch size; a decaying step size is a stated open direction.
- The stationary distribution is what the iterates converge to as the number of iterations grows; the paper does not prove that a finite training run reaches it.
