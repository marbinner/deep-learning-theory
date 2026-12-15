---
type: paper
title: "Training GANs with Optimism"
authors: [Constantinos Daskalakis, Andrew Ilyas, Vasilis Syrgkanis, Haoyang Zeng]
year: 2018
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1711.00141"
summary: Shows that gradient descent cycles on a mean-learning Wasserstein GAN and that optimistic mirror descent converges in the last iterate on bilinear zero-sum games.
review: draft
---

## What it shows

- In a mean-learning WGAN whose data are a Gaussian with identity covariance and unknown mean, whose generator shifts Gaussian noise by its parameter, and whose discriminator is linear, the paper simulates simultaneous gradient descent and reports a limit cycle around the equilibrium, while optimistic mirror descent reaches the mean in the last iterate (Section 3, Figure 1).
- The paper reports that the limit cycle of gradient descent persists on the same example with a gradient penalty, with momentum or Nesterov momentum, and with more discriminator than generator updates, although these modifications narrow it (Appendix B, Figure 5).
- For a bilinear zero-sum game, gradient descent diverges from every nonzero initialization in the identity-matrix case (Proposition 1), while optimistic mirror descent with a small enough constant step size converges in the last iterate to a neighborhood of the equilibrium set (Theorem 1).
- Stochastic optimistic mirror descent and optimistic Adam are evaluated on WGAN training for DNA sequences and CIFAR-10 images, where they reach lower KL divergence or higher inception score than the gradient-descent baselines in the experiments reported (Sections 5 and 6).

## Limits

- The last-iterate convergence theorem is for bilinear zero-sum games with a small constant step size and a condition on the initialization; the paper states it as theoretical evidence for GANs, not as a convergence theorem for neural GAN training.
- The mean-learning example is a simulation of a bilinear zero-sum game; the paper reports the cycle and its persistence under modifications rather than proving those statements for every step size and modification.
- The DNA-sequence and image experiments measure KL divergence and inception score on the chosen datasets and architectures; they do not prove convergence of the generated distribution in general.

## What this note holds

The title, authors and identifier are from arXiv `1711.00141`; the paper is an ICLR 2018 poster (OpenReview forum `SJJySbbAZ`). Its first arXiv version is 2017-11 and its latest version 2018-02-14, and the text read is arXiv's rendering, so this note cites the arXiv rendering of the ICLR 2018 paper.
