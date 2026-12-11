---
type: paper
title: "Posterior Collapse and Latent Variable Non-identifiability"
authors: [Yixin Wang, David M. Blei, John P. Cunningham]
year: 2023
venue: Advances in Neural Information Processing Systems (NeurIPS), 2021
arxiv: "2301.00537"
summary: "The posterior of a latent variable collapses if and only if the latent is not identifiable in the generative model, so collapse belongs to the model and the data; injective likelihoods keep the latents identifiable."
review: draft
---

## What it shows

- Theorem 1: the local latent variables are non-identifiable at a parameter value if and only if the posterior of the latent variables collapses, the posterior equal to the prior for every observation (Section 2.1).
- From it, posterior collapse is not specific to flexible neural networks or to variational inference: it can occur in classical probabilistic models fitted with exact inference, which the paper demonstrates for Gaussian mixture models, probabilistic PCA and a Gaussian mixture VAE (Sections 1 and 2.2, Appendix A).
- The latent-identifiable VAE (lidvae) replaces the likelihood's neural network with a composition of two Brenier maps, gradients of input-convex neural networks, and a full-column-rank matrix, which is injective; Proposition 2 states that its latent variable is identifiable and that for any VAE-generated data distribution an lidvae generates the same distribution (Section 3).
- Inference in an lidvae is the classical evidence lower bound maximization, with no special objective; the price is the computational cost of gradients of gradients (Section 3.2). Empirically, lidgmvae on images and lidsvae on text mitigate collapse, with a higher active-unit fraction, a larger posterior-prior divergence and a larger mutual information than the VAE and its variants on images and generally so on text (Section 4).

## Limits

The equivalence of Theorem 1 is stated at a given parameter value and for the exact posterior; the paper abstracts away computation and considers the ideal case of an exact variational approximation, noting that a restrictive variational family can collapse a posterior that the exact one does not. Injectivity of the likelihood buys latent-variable identifiability, not identifiability of the whole model: injectivity does not guarantee that the lidvae's latents and parameters are jointly identifiable (Section 5). The experiments are runs of one estimator on subsampled datasets and report the paper's own metrics.

## Relations

The paper's identifiability notion is the same one as in [[khemakhem2020variational]], applied to the training criterion of the VAE of [[kingma2014autoencoding]]: where that paper conditions the prior on an auxiliary variable, this one restricts the likelihood.
