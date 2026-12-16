---
type: definition
kind: object
summary: "A variational autoencoder whose encoder and decoder are neural networks and whose decoder is a Gaussian observation model with a scalar observation variance."
axis: architecture
source: "[[lucas2019dont]]"
locator: "Section 5, Eq. (10)"
review: draft
---

A **deep Gaussian variational autoencoder** is a [[Variational autoencoder (definition)|variational autoencoder]] with a neural-network encoder and decoder, where the decoder defines a Gaussian observation model with mean given by the decoder network and an isotropic observation variance. The source writes the decoder as `D_theta` and the encoder as `E_phi`; the observation variance is a scalar that can be fixed or learned.

```quote
The deep Gaussian VAE consists of a decoder $D_{\theta}$ and an encoder $E_{\phi}$. The ELBO objective can be expressed as,

$$\mathcal{L}(\mathbf{x};\theta,\phi)~=~-\mathrm{KL}(q_{\phi}(\mathbf{z}\mid\mathbf{x})\>\|\>p(\mathbf{z}))-\frac{1}{2\sigma^{2}}\mathbb{E}_{q_{\phi}(\mathbf{z}|\mathbf{x})}\left[\lVert D_{\theta}(\mathbf{z})-\mathbf{x}\rVert^{2}\right]-\frac{1}{2}\log(2\pi\sigma^{2})$$

(10)
```

> [!notation]
> - $\psi$ — the variational parameters of the approximate posterior, the encoder of the deep Gaussian variational autoencoder; the source writes `\phi`.

## Remarks

- The objective of the source's Eq. (10) is the evidence lower bound under a Gaussian observation model, with the decoder network mapping the latent to the observation mean ([[lucas2019dont]], Section 5).
- The source notes that for a given beta-VAE KL weight one can find a corresponding observation variance (and a learning rate) such that the gradient updates to the network parameters are identical, connecting the observation variance with the beta-weighted objective ([[lucas2019dont]], Section 5).
- The source writes the encoder parameters as `\phi` and the observation variance as `\sigma^2`; this wiki writes the parameters of the approximate posterior as $\psi$ and calls the variance the observation variance, because $\sigma$ is the standard deviation of the label noise throughout the wiki.
