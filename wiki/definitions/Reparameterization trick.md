---
type: definition
kind: procedure
summary: "Writing a sample of the latent variable as a differentiable function of an independent noise variable and the observation, so an expectation over the approximate posterior becomes an expectation over the noise."
axis: algorithm
source: "[[kingma2014autoencoding]]"
locator: "Section 2.4"
review: draft
---

Let $z \sim q_\psi(z \mid x)$ be a sample from a conditional distribution parameterized by $\psi$, and suppose $z$ can be written as

$$z = h_\psi(\xi, x), \qquad \xi \sim P(\xi),$$

with $P(\xi)$ a fixed distribution of the noise $\xi$ independent of $\psi$ and $h_\psi$ a differentiable function of $\psi$. Then an expectation over $q_\psi$ becomes an expectation over the noise,

$$\mathbb{E}_{q_\psi(z \mid x)}\left[ v(z) \right] = \mathbb{E}_{P(\xi)}\left[ v(h_\psi(\xi, x)) \right] \simeq \frac{1}{N} \sum_{n=1}^{N} v(h_\psi(\xi^{(n)}, x)), \qquad \xi^{(n)} \sim P(\xi),$$

whose Monte Carlo estimate is differentiable with respect to $\psi$: the gradient passes through $h_\psi$, and the distribution of the noise does not depend on $\psi$.

For the Gaussian case, the example of the source, $z = \mu(x) + s(x)\,\xi$ with $\xi \sim \mathcal{N}(0, I)$, where $\mu(x)$ and $s(x)$ are outputs of the encoder: the noise scales the deviation from the mean coordinate by coordinate. The source lists three ways to find such a representation: a tractable inverse CDF of $q_\psi$ applied to a uniform noise; any location-scale family, with its standard member as the noise; and composition, expressing the variable as a differentiable transformation of other random variables.

> [!notation]
> - $q_\psi$ — the approximate posterior of the latent given the observation, a conditional density with variational parameters $\psi$.
> - $\psi$ — the variational parameters. The source writes `boldsymbol{\phi}`; this wiki writes $\varphi$ for the activation, so the parameters take $\psi$. The letter `phi` is reserved for the activation.
> - $h_\psi$ — the reparameterizing function: a differentiable map of the noise and the observation to a sample of the approximate posterior. The source writes `g_{\boldsymbol{\phi}}`; this wiki reserves $g$ for the mixing function of [[Conditionally factorial latent-variable model]], so the map takes $h$.
> - $\xi$ — the auxiliary noise variable, drawn from the fixed distribution $P(\xi)$. The source writes `boldsymbol{\epsilon}`; this wiki reserves $\varepsilon$ for the observation noise, so the noise takes $\xi$.
> - $P$ — the fixed distribution of the noise. The source writes `p`; this wiki reserves that letter for the number of trainable parameters, and $\mathbb{P}$ for the probability of an event.
> - $v$ — any function of the latent variable whose expectation is estimated. The source writes `f`; this wiki reserves that letter for the output of a model.
> - $N$ — the number of samples in the Monte Carlo estimate. The source writes `L`, which this wiki reserves for the depth of a network.
> - $\mu$, $s$ — the mean vector and the standard deviation vector of the diagonal Gaussian approximate posterior of the source's example, outputs of the encoder. The source writes `mu` and `sigma`; this wiki reserves $\sigma$ for the label noise.

```quote
It is then often possible to express the random variable $\mathbf{z}$ as a deterministic variable $\mathbf{z}=g_{\boldsymbol{\phi}}(\boldsymbol{\epsilon},\mathbf{x})$, where $\boldsymbol{\epsilon}$ is an auxiliary variable with independent marginal $p(\boldsymbol{\epsilon})$, and $g_{\boldsymbol{\phi}}(.)$ is some vector-valued function parameterized by $\boldsymbol{\phi}$. [...] This reparameterization is useful for our case since it can be used to rewrite an expectation w.r.t $q_{\boldsymbol{\phi}}(\mathbf{z}|\mathbf{x})$ such that the Monte Carlo estimate of the expectation is differentiable w.r.t. $\boldsymbol{\phi}$. [...] Take, for example, the univariate Gaussian case: let $z\sim p(z|x)=\mathcal{N}(\mu,\sigma^{2})$. In this case, a valid reparameterization is $z=\mu+\sigma\epsilon$, where $\epsilon$ is an auxiliary noise variable $\epsilon\sim\mathcal{N}(0,1)$.
```

## Remarks

- The trick is what makes the gradient of the [[Evidence lower bound]] with respect to the variational parameters tractable: without it the score-function estimator of the gradient has very high variance — the source says "impractical for our purposes" (Section 2.2) — and with it the estimator is unbiased and can be optimized by stochastic gradient ascent ([[kingma2014autoencoding]], Section 2.3).
- The reparameterization exists for the distribution families the source lists, not for every approximate posterior; where none of its three approaches applies, the source says good approximations to the inverse CDF exist (Section 2.4).
- The source writes `g_{\boldsymbol{\phi}}(\boldsymbol{\epsilon},\mathbf{x})`, `p(\boldsymbol{\epsilon})`, `f` and `L`; the wiki writes $h_\psi(\xi, x)$, $P(\xi)$, $v$ and $N$.