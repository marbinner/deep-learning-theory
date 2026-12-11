---
type: definition
kind: object
summary: "The variational lower bound on the log marginal likelihood: the expected joint log-likelihood minus the log of the approximate posterior."
axis: objective
source: "[[kingma2014autoencoding]]"
locator: "Section 2.2, Eqs. (1)–(3)"
review: draft
---

For a latent-variable model with a prior $P_\theta(z)$ and a conditional density $P_\theta(x \mid z)$, an observation $x$, and an approximate posterior $q_\psi(z \mid x)$ of the latent variable $z$, the **evidence lower bound** is

$$\mathcal{E}(\theta, \psi; x) := \mathbb{E}_{q_\psi(z \mid x)}\left[ \log P_\theta(x, z) - \log q_\psi(z \mid x) \right] = \log P_\theta(x) - \operatorname{KL}\bigl( q_\psi(z \mid x) \,\Vert\, P_\theta(z \mid x) \bigr),$$

and the identity behind it is

$$\log P_\theta(x) = \operatorname{KL}\bigl( q_\psi(z \mid x) \,\Vert\, P_\theta(z \mid x) \bigr) + \mathcal{E}(\theta, \psi; x).$$

It is a lower bound on the marginal log-likelihood because the divergence is non-negative, and it equals the marginal log-likelihood exactly when the approximate posterior equals the true one. Writing the joint density as $P_\theta(x \mid z)\, P_\theta(z)$ and adding and subtracting $\log P_\theta(z)$ gives the second form,

$$\mathcal{E}(\theta, \psi; x) = \mathbb{E}_{q_\psi(z \mid x)}\left[ \log P_\theta(x \mid z) \right] - \operatorname{KL}\bigl( q_\psi(z \mid x) \,\Vert\, P_\theta(z) \bigr),$$

an expected log-likelihood of the observation given the latent, a reconstruction term, minus a divergence of the approximate posterior from the prior, a regularizer.

> [!notation]
> - $\mathcal{E}$ — the evidence lower bound of one observation at given parameter values. The source writes `mathcal{L}`; this wiki reserves that symbol for the training objective, so the bound takes $\mathcal{E}$.
> - $z$ — the latent variable of one observation.
> - $q_\psi$ — the approximate posterior of the latent given the observation, a conditional density with variational parameters $\psi$.
> - $\psi$ — the variational parameters: the parameters of the approximate posterior. The source writes `boldsymbol{\phi}`; this wiki writes $\varphi$ for the activation, so the parameters take $\psi$. The letter `phi` is reserved for the activation.
> - $P_\theta$ — the generative model of the observation and the latent, with parameters $\theta$: the prior on the latent and the conditional density of the observation. The letter `p` is the number of trainable parameters, so the density takes the capital subscripted form $P_\theta$, as in [[Identifiability of a model]].

```quote
$\displaystyle\log p_{\boldsymbol{\theta}}(\mathbf{x}^{(i)})=D_{KL}(q_{\boldsymbol{\phi}}(\mathbf{z}|\mathbf{x}^{(i)})||p_{\boldsymbol{\theta}}(\mathbf{z}|\mathbf{x}^{(i)}))+\mathcal{L}(\boldsymbol{\theta},\boldsymbol{\phi};\mathbf{x}^{(i)})$ [...] The first RHS term is the KL divergence of the approximate from the true posterior. Since this KL-divergence is non-negative, the second RHS term [...] is called the (variational) lower bound on the marginal likelihood of datapoint $i$, and can be written as: [...] which can also be written as: $$\mathcal{L}(\boldsymbol{\theta},\boldsymbol{\phi};\mathbf{x}^{(i)})=-D_{KL}(q_{\boldsymbol{\phi}}(\mathbf{z}|\mathbf{x}^{(i)})||p_{\boldsymbol{\theta}}(\mathbf{z}))+\mathbb{E}_{q_{\boldsymbol{\phi}}(\mathbf{z}|\mathbf{x}^{(i)})}\left[\log p_{\boldsymbol{\theta}}(\mathbf{x}^{(i)}|\mathbf{z})\right]$$
```

## Remarks

- The source writes the divergence `D_{KL}` and the bound `mathcal{L}`; this wiki writes $\operatorname{KL}$, whose arguments are the approximate posterior on the left and the distribution it is compared with on the right, and $\mathcal{E}$ for the bound.
- The bound is defined for one observation; the marginal likelihood of a dataset is the sum over its datapoints when they are i.i.d., and so is the bound ([[kingma2014autoencoding]], Section 2.2).
- The expectation over $q_\psi(z \mid x)$ is usually intractable; the [[Reparameterization trick]] turns it into an average over a noise variable that can be differentiated, and the source's estimator of Section 2.3 is what makes the bound usable as a training objective.
- The name in this note follows the later literature, which calls the same quantity the evidence lower bound, ELBO; the source calls it the variational lower bound.