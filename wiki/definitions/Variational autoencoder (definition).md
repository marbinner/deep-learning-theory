---
type: definition
kind: object
summary: "A generative model of data with a continuous latent variable per datapoint, trained with a neural-network model of the latent's posterior by maximizing the evidence lower bound."
axis: [data, architecture, objective]
source: "[[kingma2014autoencoding]]"
locator: "Sections 2.1, 2.3 and 3"
review: draft
---

A **variational autoencoder** is a generative model of data with a continuous latent variable per datapoint, together with a neural-network model of the posterior of that latent variable, trained jointly by maximizing an estimator of its [[Evidence lower bound|variational lower bound]].

The model of one observation is a prior $P_\theta(z)$ on the latent variable $z \in \mathbb{R}^r$ and a conditional density $P_\theta(x \mid z)$ of the observation $x \in \mathbb{R}^d$ given the latent, both parameterized by $\theta$, the decoder computed by a neural network; the source's example takes the prior to be a fixed standard Gaussian, which carries no parameters. The observation and the latent are drawn as $z \sim P_\theta(z)$, $x \sim P_\theta(x \mid z)$. The **recognition model** $q_\psi(z \mid x)$ is a second neural network that approximates the intractable posterior $P_\theta(z \mid x)$, and its parameters $\psi$ are trained with $\theta$. The source calls $q_\psi(z \mid x)$ the probabilistic encoder, since given a datapoint it produces a distribution over the possible values of the code $z$, and $P_\theta(x \mid z)$ the probabilistic decoder ([[kingma2014autoencoding]], Section 2.1). When the recognition model is a neural network and both are optimized jointly by the AEVB algorithm, "we arrive at the variational auto-encoder" (Section 1).

The worked example of the source takes the prior to be the centered isotropic Gaussian $P_\theta(z) = \mathcal{N}(0, I_r)$, so the prior carries no parameters; the recognition model to be a Gaussian with diagonal covariance whose mean and standard deviation are outputs of an encoding MLP; and the decoder to be a Gaussian or Bernoulli MLP, so that the true posterior $P_\theta(z \mid x)$ is intractable (Section 3). The divergence term of the bound is then available in closed form (Appendix B), and the estimator of the objective is

$$\mathcal{E}(\theta, \psi; x) \simeq \frac{1}{2}\sum_{j=1}^{r}\left( 1 + \log\bigl((s_j)^2\bigr) - (\mu_j)^2 - (s_j)^2 \right) + \frac{1}{N}\sum_{n=1}^{N} \log P_\theta(x \mid z^{(n)}) ,$$

with $z^{(n)} = \mu + s\,\xi^{(n)}$ and $\xi^{(n)} \sim \mathcal{N}(0, I_r)$ drawn by the [[Reparameterization trick|reparameterization trick]] (Eq. (10)).

> [!notation]
> - $z$ — the latent variable of one observation.
> - $r$ — the dimension of the latent space. The source writes `J` in its closed-form divergence term and `N_{\mathbf{z}}` in its figures.
> - $q_\psi$ — the recognition model: the approximate posterior of the latent given the observation, a conditional density with variational parameters $\psi$.
> - $\psi$ — the variational parameters: the parameters of the recognition model. The source writes `boldsymbol{\phi}`; this wiki writes $\varphi$ for the activation, so the parameters take $\psi$. The letter `phi` is reserved for the activation.
> - $P_\theta$ — the generative model of the observation and the latent, with parameters $\theta$: the prior on the latent and the conditional density of the observation. The letter `p` is the number of trainable parameters, so the density takes the capital subscripted form $P_\theta$, as in [[Identifiability of a model]].
> - $\mu$, $s$ — the mean vector and the standard deviation vector of the diagonal Gaussian recognition model, outputs of the encoding MLP at the observation. The source writes `mu` and `sigma`; this wiki reserves $\sigma$ for the label noise.
> - $\xi$ — the auxiliary noise variable, drawn from the standard normal. The source writes `boldsymbol{\epsilon}`; this wiki reserves $\varepsilon$ for the observation noise, so the noise takes $\xi$.
> - $N$ — the number of samples in the Monte Carlo estimate. The source writes `L`, which this wiki reserves for the depth of a network.
> - $\mathcal{E}$ — the evidence lower bound of one observation at given parameter values. The source writes `mathcal{L}`; this wiki reserves that symbol for the training objective, so the bound takes $\mathcal{E}$.

```quote
Let the prior over the latent variables be the centered isotropic multivariate Gaussian $p_{\boldsymbol{\theta}}(\mathbf{z})=\mathcal{N}(\mathbf{z};\mathbf{0},\mathbf{I})$. Note that in this case, the prior lacks parameters. [...] Note the true posterior $p_{\boldsymbol{\theta}}(\mathbf{z}|\mathbf{x})$ is in this case intractable. [...] In a similar vein we will refer to $p_{\boldsymbol{\theta}}(\mathbf{x}|\mathbf{z})$ as a probabilistic decoder, since given a code $\mathbf{z}$ it produces a distribution over the possible corresponding values of $\mathbf{x}$. [...] For the case of an i.i.d. dataset and continuous latent variables per datapoint, we propose the Auto-Encoding VB (AEVB) algorithm. [...] When a neural network is used for the recognition model, we arrive at the variational auto-encoder.
```

## Remarks

- The marginal log-likelihood equals the bound plus the divergence of the approximate posterior from the true one, so maximizing the bound is exact maximum likelihood only in the limit of a recognition model that reaches the true posterior ([[Evidence lower bound]]).
- The definition fixes three parts of the setup: the observations are drawn i.i.d. from a distribution with a continuous latent variable per datapoint (`data`); the function classes are the two neural networks of the encoder and the decoder (`architecture`); and the objective is the variational lower bound, a surrogate for the marginal likelihood (`objective`). The algorithm that maximizes the bound by stochastic gradient ascent is the source's AEVB (Algorithm 1); it is not part of this definition.
- The source writes the divergence `D_{KL}`, the mean and the standard deviation `mu` and `sigma`, the noise `boldsymbol{\epsilon}` and the number of latent samples `L`; this wiki writes $\operatorname{KL}$, the mean and the standard deviation $\mu$ and $s$, the noise $\xi$ and the sample count $N$, because the wiki reserves $\sigma$ for the label noise, $L$ for the depth and `boldsymbol{\phi}` for the variational parameters (it writes $\psi$).
- The experiments of the source train the parameters by approximate MAP estimation, adding a small weight decay term corresponding to a standard Gaussian prior on the generative parameters ([[kingma2014autoencoding]], Section 5); that is an addition to the objective of this definition, not part of it.
- The prior is not fixed by the definition: the source notes the technique "can be applied to the case $q_\psi(z)$, i.e. where we do not condition on $x$, as well" (Section 2.3), and later work conditions the prior on an observed variable ([[khemakhem2020variational]]).