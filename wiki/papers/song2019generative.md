---
type: paper
title: "Generative Modeling by Estimating Gradients of the Data Distribution"
authors: [Yang Song, Stefano Ermon]
year: 2019
venue: "Advances in Neural Information Processing Systems (NeurIPS), 2019"
arxiv: "1907.05600"
summary: "Builds a generative model on the score of the data: it trains a noise-conditional score network with denoising score matching and samples with annealed Langevin dynamics, and generates images on MNIST, CelebA and CIFAR-10."
review: draft
---

## What it shows

- Score-based generative modeling has two parts: estimate the score of the data distribution with score matching, then sample with Langevin dynamics, which needs only the score (Section 2).
- The score matching objective is the expected squared distance between the score network and the data score, and it is equivalent, up to a constant, to the expectation of the trace of the network's Jacobian plus half its squared norm (Section 2.1). The paper attributes the equivalence to earlier work and uses it to train the network directly.
- Two variants avoid the trace of the Jacobian: **denoising score matching** perturbs the data with a noise distribution and regresses the score of the conditional distribution, and **sliced score matching** projects the score onto random directions (Section 2.1).
- The data score is undefined when the data lie on a low-dimensional manifold, and score matching is consistent only when the support of the data is the whole space (Section 3.1, citing Theorem 2 of the original paper).
- In low-density regions there are too few samples to estimate the score accurately, and Langevin dynamics with the exact score can recover the modes of a mixture with the wrong relative weights (Sections 3.2.1 and 3.2.2).
- To address both problems, the paper trains one **noise conditional score network** at several noise levels with denoising score matching, and samples with **annealed Langevin dynamics**, which starts at the largest noise and lowers it (Sections 4.1 to 4.3, Algorithm 1).
- On MNIST, CelebA and CIFAR-10 the model generates image samples, with an inception score of 8.87 on CIFAR-10, and the score network is used for image inpainting (Section 5).

## Limits

- The sampling is approximate: with a fixed step size and a finite number of steps the Langevin chain is not an exact sampler and a Metropolis-Hastings correction is neglected; the paper assumes the error is negligible (Section 2.2).
- The denoising score estimates the score of the noised distribution. It approximates the score of the data only when the noise is small enough (Section 2.1).
- The paper gives no theorem that a trained score network reaches the minimizer of its objective; the statements about the optimum are cited from earlier work (Section 2.1).
- The evidence is experimental on three image datasets, with architectures and noise levels chosen by the authors (Sections 4 and 5, Appendix A).