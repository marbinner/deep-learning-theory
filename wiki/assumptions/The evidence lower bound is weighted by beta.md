---
type: assumption
summary: "The training objective is the evidence lower bound with its KL term multiplied by a coefficient beta; at beta equal to one it is the evidence lower bound."
axis: objective
source: "[[wang2022posterior]]"
locator: "Section 3, Eq. (3)"
review: draft
---

The training objective is the beta-weighted evidence lower bound: the expected log-likelihood of the observation given the latent minus $\beta$ times the Kullback-Leibler divergence of the recognition model from the prior. When $\beta=1$ it is the [[Evidence lower bound|evidence lower bound]]. The source weights the KL term by a coefficient $\beta$ ([[wang2022posterior]], Section 3 and Eq. (3)); [[ichikawa2023learning]] also includes an L2 penalty on the encoder and decoder weights in its training objective (Section 3, Eq. (8)).

```quote
Specifically, the encoder is defined as $z=W^{\top}x+\epsilon$, where $\epsilon\sim\mathcal{N}(0,\Sigma)$ is the noise distribution introduced by the reparameterization trick where the variance matrix $\Sigma={\rm diag}(\sigma_{1}^{2},...,\sigma_{d_{1}}^{2})$ is assumed to be diagonal and independent from $x$. The decoder parametrizes the distribution $p(y|z)=\mathcal{N}(Uz,\eta_{\rm dec}^{2}I)$, where the variance $\eta_{\rm dec}^{2}I$ is to be isotropic and input-independent. [...] Lastly, we weigh the KL term by a coefficient $\beta$, which is a common practice in VAE training (Higgins et al.,, 2016).
```

> [!notation]
> - $\beta$ — the weight of the KL term in the objective; the source writes it `\beta`.

## Remarks

The weight generalizes the objective of [[Variational autoencoder (definition)]], whose KL weight is one. [[ichikawa2023learning]] uses the same beta-weighted objective with an L2 penalty on the encoder and decoder weights; the theorem of that paper cited here takes the L2 penalty parameter to be zero.
