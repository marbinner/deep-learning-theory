---
type: paper
title: "Non-Gaussianity of Stochastic Gradient Noise"
authors: [Abhishek Panigrahi, Raghav Somani, Navin Goyal, Praneeth Netrapalli]
year: 2019
venue: "arXiv preprint"
arxiv: "1910.09626"
doi: 10.48550/arXiv.1910.09626
summary: Tests the stochastic gradient noise of trained networks for Gaussianity and finds it Gaussian for large batches early in training, contrary to the stable-distribution account.
review: draft
---

## What it shows

- Tests the stochastic gradient noise for Gaussianity by projecting it along 1000 random directions and applying the Shapiro-Wilk and Anderson-Darling tests, in a three-layer fully connected network, AlexNet, ResNet18 and VGG16, with and without batch normalization, on CIFAR-10 and MNIST, with batch sizes 32, 256 and 4096 and learning rates $10^{-1}$, $10^{-2}$ and $10^{-3}$.
- For batch size 4096 the noise is accepted as Gaussian throughout training; for batch size 32 it is rejected throughout; for batch size 256 it is Gaussian at the beginning of training and non-Gaussian later. See [[Gradient noise is Gaussian for large minibatches early in training]].
- Since a vector whose every one-dimensional marginal is Gaussian is multivariate Gaussian, the outcome of the tests in the 1000 random directions is evidence that the noise vectors, and not only their projections, are Gaussian in those settings; the authors say that this suggests but does not prove it.
- Argues that the tail-index estimate of [[simsekli2019tail]] rests on two assumptions that its data do not meet: that the noise is stable, and that its coordinates are independent and identically distributed.

## Limits

- The conclusion is about the early phase of training for the intermediate batch size, and about the tested architectures and datasets; the paper does not test a regression task or a language model.
- The tests accept a Gaussian hypothesis; they do not measure a tail index, and acceptance on a finite sample does not prove that the tail is Gaussian.
- The paper is an arXiv preprint and reports no venue.
