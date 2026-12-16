---
type: result
summary: "For a linear Gaussian VAE, the evidence lower bound adds no local maxima beyond those of probabilistic PCA and shares its global maximum and scaled principal components."
rigor: proved
kind: theorem
provenance: published
source: "[[lucas2019dont]]"
locator: "Theorem 1, with Lemma 1 and Corollary 1"
assumes: ["[[Evidence lower bound]]", "[[Linear Gaussian variational autoencoder]]"]
independent-of: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Variational autoencoders]]"]
about: ["[[Latent variables ignored by a decoder]]"]
review: draft
---

For a [[Linear Gaussian variational autoencoder|linear Gaussian variational autoencoder]], the [[Evidence lower bound|evidence lower bound]] has no local maximum that is not already a local maximum of the log marginal likelihood of probabilistic PCA. Its global maximum coincides with the global maximum of probabilistic PCA (Lemma 1), and at that maximum the columns of the decoder are the scaled principal components of the data (Corollary 1). In the pPCA model, stationary points with some decoder columns set to zero correspond to posterior collapse of the omitted latent coordinates; the source analyzes their stability as a function of the observation variance (Section 4.1).

```quote
#### Lemma 1 .

The global maximum of the ELBO objective (Eq. (4)) for the linear VAE (Eq. (9)) is identical to the global maximum for the log marginal likelihood of pPCA (Eq. (5)).
[...]
#### Corollary 1 .

The global maximum of the ELBO objective (Eq. (4)) for the linear VAE (Eq. (9)) has the scaled principal components as the columns of the decoder network.
[...]
#### Theorem 1 .

The ELBO objective for a linear VAE does not introduce any additional local maxima to the pPCA model.
```

## Proof

In the source, Theorem 1 is proved by a sketch completed in Appendix C: at stationary points whose decoder columns are orthogonal the variational posterior is tight and the bound equals the log marginal likelihood; if the decoder columns are not orthogonal, an infinitesimal rotation of the decoder's right-singular vectors increases the bound while leaving the log marginal likelihood unchanged, so any additional stationary point is a saddle point ([[lucas2019dont]], Section 4.2). Lemma 1 matches the global optimum of the linear VAE to that of pPCA, and Corollary 1 follows from the pPCA maximum-likelihood solution.

## Remarks

- The theorem is about the landscape of the linear Gaussian model, not about a training algorithm: it says where local maxima can occur, not how fast stochastic optimization reaches one.
- In pPCA, large fixed observation variance can make a stationary point with some zero decoder columns a local maximum of the log marginal likelihood, and the source reports that deep nonlinear Gaussian VAEs initialized with large observation variance tend to collapse even when the variance is learned ([[lucas2019dont]], Section 4.1 and Section 6.2). The source also reports that KL annealing can give temporary relief from collapse in its MNIST experiments when the observation variance is fixed (Appendix E.1, Figure 7).
