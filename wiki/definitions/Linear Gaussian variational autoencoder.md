---
type: definition
kind: object
summary: "A variational autoencoder whose encoder and decoder are linear Gaussian maps with diagonal covariances and a centered Gaussian prior."
axis: architecture
source: "[[lucas2019dont]]"
locator: "Section 4.2, Eq. (9)"
architectures: ["[[Variational autoencoders]]"]
review: draft
---

A **linear Gaussian variational autoencoder** is a [[Variational autoencoder (definition)|variational autoencoder]] in which the decoder is a Gaussian distribution whose mean is a linear function of the latent, the recognition model is a Gaussian distribution whose mean is a linear function of the observation with a diagonal covariance, and the prior is a centered Gaussian. The source's example uses a shared diagonal covariance for the recognition model and an isotropic observation variance.

```quote
We now show that linear VAEs can recover the globally optimal solution to Probabilistic PCA. We will consider the following VAE model,

$\displaystyle\begin{split}p(\mathbf{x}\mid\mathbf{z})~=~\mathcal{N}(\mathbf{W}\mathbf{z}+\boldsymbol{\mu},\sigma^{2}\mathbf{I}),\\
q(\mathbf{z}\mid\mathbf{x})~=~\mathcal{N}(\mathbf{V}(\mathbf{x}-\boldsymbol{\mu}),\mathbf{D}),\end{split}$

(9)

where $\mathbf{D}$ is a diagonal covariance matrix, used globally for all of the data points. While this is a significant restriction compared to typical VAE architectures, which define
an amortized variance for each input point, this is sufficient to recover the global optimum of the probabilistic model.
```

## Remarks

- The definition fixes the architecture of the encoder, decoder and prior; it does not fix the data distribution, the objective or the training algorithm.
- [[wang2022posterior]] uses the same linear Gaussian architecture for a general target $y$; when $y=x$ it reduces to the linear VAE of [[lucas2019dont]]. [[ichikawa2023learning]] uses the same architecture with the observation covariance set to the identity matrix.
