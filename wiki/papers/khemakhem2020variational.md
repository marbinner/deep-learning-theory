---
type: paper
title: "Variational Autoencoders and Nonlinear ICA: A Unifying Framework"
authors: [Ilyes Khemakhem, Diederik P. Kingma, Ricardo Pio Monti, Aapo Hyvärinen]
year: 2020
venue: Proceedings of the 23rd International Conference on Artificial Intelligence and Statistics (AISTATS), pp. 2207–2217
arxiv: "1907.04809"
summary: Shows that a deep latent-variable model whose factorized prior is conditioned on an observed auxiliary variable is identifiable up to a linear transformation of its sufficient statistics, and that models with an unconditional prior are not.
review: draft
---

## What it shows

- A deep latent-variable model generates an observation by applying an injective mixing function to latent variables and adding independent noise; the latent variables have a factorized exponential-family prior whose parameters depend on an observed auxiliary variable.
- The paper calls the model and its estimation by a variational autoencoder the identifiable VAE, or iVAE.
- Theorem 1 shows that the parameters of this model are identifiable up to an invertible linear transformation of the vector of sufficient statistics, and Theorems 2 and 3 reduce the transformation to a permutation for sufficient statistics of order $k \geq 2$ and for order $k = 1$ under a further condition.
- Theorem 5 in Appendix D.2 states the construction adapted from Hyvärinen and Pajunen (1999): any random vector can be transformed so that its components are independent and standard Gaussian. The paper uses it to argue that a nonlinear latent-variable model with an unconditional prior is not identifiable.

## Limits

The identifiability is of the generative model's parameters in the limit of infinite data, and it is an equivalence-class notion: the sufficient statistics, not the latents themselves, are recovered up to the transformations the theorems state. The experiments are on synthetic non-stationary time series with a known generating model, where the paper reports the correlation between the recovered and the true sources, and on fMRI data for causal discovery, where it reports the estimated graphs; they are runs of one estimator.

## Relations

The paper builds on nonlinear ICA with auxiliary variables and states that its result applies to any consistent estimator of a deep latent-variable model, not only to the variational autoencoder.
