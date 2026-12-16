---
type: paper
title: "Variational Lossy Autoencoder"
authors: [Xi Chen, Diederik P. Kingma, Tim Salimans, Yan Duan, Prafulla Dhariwal, John Schulman, Ilya Sutskever, Pieter Abbeel]
year: 2017
venue: "ICLR 2017"
arxiv: "1611.02731"
summary: "Shows that an expressive decoder can make the optimal variational posterior equal the prior, and proposes a variational lossy autoencoder that controls where information is encoded."
review: draft
---

## What it shows

- An information-preference argument from bits-back coding: if the decoder $P(x \mid z)$ can model the data distribution without using $z$, the true posterior equals the prior and the optimal approximate posterior can be set to the prior, so the latent is ignored at the optimum of the variational bound (Section 2.2).

> [!notation]
> - $P$ — the decoder: the conditional density of the observation given the latent variable.
> - $z$ — the latent variable.
- A powerful autoregressive decoding distribution such as an RNN can model arbitrarily complex distributions without the latent, so information that the decoder can model locally is encoded locally and only the remainder is encoded in the latent (Section 2.2).
- The variational lossy autoencoder (VLAE) uses an autoregressive decoder together with a factorized or autoregressive flow prior and inverse autoregressive flow posterior to place information explicitly; on statically binarized MNIST its converged model uses a much smaller expected KL than a factorized-decoder VAE (Sections 3 and 4.1).
- The source discusses KL annealing and free bits as ways to smooth optimization and compensate for part of the bits-back coding inefficiency (Section 2.2).

## Limits

The information-preference statement is an asymptotic observation of bits-back coding, not a theorem about finite optimization: the source says it holds only when the variational lower bound can be optimized well, and that it does not replace free bits or KL annealing (Section 2.2). The experiments are image benchmarks, and the paper reports its own training and evaluation protocols.
