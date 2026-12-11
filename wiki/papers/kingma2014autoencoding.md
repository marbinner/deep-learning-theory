---
type: paper
title: "Auto-Encoding Variational Bayes"
authors: [Diederik P. Kingma, Max Welling]
year: 2013
venue: arXiv preprint
arxiv: "1312.6114"
summary: "A reparameterization of the variational lower bound makes maximum-likelihood learning of a latent-variable model with a neural-network recognition model tractable: the variational autoencoder."
review: draft
---

## What it shows

- A reparameterization of the variational lower bound, writing a sample of the latent variable as a differentiable function of an independent noise variable, turns the expectation of the bound into a Monte Carlo average that can be differentiated with respect to both the generative parameters and the parameters of the recognition model, and optimized by standard stochastic gradient methods (Section 2.4).
- The variational lower bound of a dataset decomposes per datapoint into an expected log-likelihood of the data given the latent variable minus a Kullback–Leibler divergence between the approximate posterior and the prior, so its maximization is a reconstruction term plus regularization towards the prior (Section 2.2, Eq. (3)).
- For an i.i.d. dataset with a continuous latent variable per datapoint, the AEVB algorithm fits a neural-network recognition model jointly with the generative model by that estimator; when the recognition model is a neural network the method is the variational auto-encoder (Section 1, Section 3).
- The worked example takes a standard Gaussian prior, a diagonal-Gaussian approximate posterior whose mean and standard deviation are outputs of an encoding MLP, and a Gaussian or Bernoulli MLP decoder, with the KL term computed in closed form (Section 3, Appendix B, Appendix C).

## Limits

The paper states no theorem: the contributions are an estimator and an algorithm, and its experiments are runs of the method on MNIST and the Frey Face dataset, compared with the wake-sleep algorithm and Monte Carlo EM on the variational lower bound and on estimates of the marginal likelihood. The bound is a lower bound: how far it is from the marginal likelihood of a trained model is not stated, except that it equals the marginal likelihood when the approximate posterior equals the true one. The reparameterization is available for the distribution families the paper lists (invertible CDF, location-scale, composition), not for every approximate posterior.

## Relations

The paper is the source of the variational autoencoder as an architecture; the pages that cite it are its definition page, the identifiability result of [[khemakhem2020variational]], which estimates by the evidence lower bound this paper introduces, and the theory of [[wang2023posterior]], which abstracts away the estimator and asks when the posterior collapses.
