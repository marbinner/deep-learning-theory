---
type: architecture
summary: "A generative model of data with a continuous latent variable per datapoint, trained by maximizing the evidence lower bound with a neural-network recognition model."
aliases: [VAE]
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A variational autoencoder is a latent-variable generative model trained by maximizing the [[Evidence lower bound|evidence lower bound]] of the marginal likelihood with a neural-network [[Variational autoencoder (definition)|recognition model]]; its posterior can collapse, and it collapses if and only if its latent variable is not identifiable ([[wang2023posterior]], Theorem 1).

The **variational autoencoder** is the architecture of [[kingma2014autoencoding]]: a generative model of data with a continuous latent variable per datapoint, a neural network that approximates the posterior of that latent given the observation, and training by stochastic gradient ascent on an estimator of the [[Evidence lower bound|evidence lower bound]]. Its structure is a prior on the latent, a conditional density of the observation given the latent, and a recognition model that stands in for the intractable true posterior; the [[Reparameterization trick|reparameterization trick]] is what makes the gradient of the bound with respect to the recognition model's parameters tractable. The later theory answers why the posterior sometimes collapses to the prior, and leaves open what a trained model determines about the latent variable. This page collects what is known about the architecture itself: what it is, what its structure assumes, and the theory that is specific to it. The general theory of identifiability of latent-variable models is stated on its own pages and linked from here.

## Definition

A variational autoencoder is specified by three parts and an objective, none of which mentions the data:

- a **prior** $P_\theta(z)$ on the latent variable $z \in \mathbb{R}^r$, a distribution from a parametric family; the source's example takes it to be a fixed standard Gaussian, which carries no parameters;
- a **decoder** $P_\theta(x \mid z)$, the conditional density of the observation $x \in \mathbb{R}^d$ given the latent, computed by a neural network; together these form the generative model $P_\theta(x, z)$;
- a **recognition model** $q_\psi(z \mid x)$, a second neural network that approximates the intractable posterior $P_\theta(z \mid x)$, with variational parameters $\psi$.

The observation and the latent are drawn as $z \sim P_\theta(z)$, $x \sim P_\theta(x \mid z)$, and the parameters $\theta$ and $\psi$ are trained jointly by maximizing an estimator of the [[Evidence lower bound|evidence lower bound]]

$$\mathcal{E}(\theta, \psi; x) = \mathbb{E}_{q_\psi(z \mid x)}\left[ \log P_\theta(x \mid z) \right] - \operatorname{KL}\bigl( q_\psi(z \mid x) \,\Vert\, P_\theta(z) \bigr),$$

an expected reconstruction term minus a divergence of the recognition model from the prior. The source calls $q_\psi(z \mid x)$ the probabilistic encoder and $P_\theta(x \mid z)$ the probabilistic decoder, and the AEVB algorithm fits the three networks by that estimator ([[kingma2014autoencoding]], Sections 2.1, 2.3 and 3). The full definition, with the source's worked example of a standard Gaussian prior, a diagonal-Gaussian recognition model and a Gaussian or Bernoulli decoder, is on the page [[Variational autoencoder (definition)]].

The estimator is tractable because of the [[Reparameterization trick|reparameterization trick]]: a sample of the latent is written as $z = \mu(x) + s(x)\,\xi$ with $\xi \sim \mathcal{N}(0, I)$, so that the expectation over $q_\psi$ becomes an expectation over the noise $\xi$ that does not depend on the parameters, and the gradient passes through the encoder's outputs $\mu$ and $s$.

> [!notation]
> - $P_\theta$ — the generative model of the observation and the latent, with parameters $\theta$: the prior $P_\theta(z)$ and the decoder $P_\theta(x \mid z)$. The letter `p` is the number of trainable parameters, so the density takes the capital subscripted form $P_\theta$.
> - $q_\psi$ — the recognition model: the approximate posterior of the latent given the observation, a conditional density with variational parameters $\psi$.
> - $\psi$ — the variational parameters: the parameters of the recognition model.
> - $r$ — the dimension of the latent space.
> - $\mathcal{E}$ — the evidence lower bound of one observation at given parameter values.
> - $\mu$, $s$ — the mean vector and the standard deviation vector of the diagonal Gaussian recognition model of the source's example, outputs of the encoder.
> - $\xi$ — the auxiliary noise variable of the reparameterization, drawn from the standard normal.

## What its structure assumes

**The data has a continuous latent variable per datapoint.** The architecture assumes that the observations are drawn independently from a distribution that factorizes as a prior on a continuous latent and a conditional density of the observation given it (`data`). This is what makes the per-datapoint bound of the [[Evidence lower bound|evidence lower bound]] the right objective: the marginal likelihood of an independent dataset is the sum of the per-datapoint marginal log-likelihoods, and the bound decomposes the same way. The architecture says nothing about what the latent stands for or how many dimensions it has.

**The function classes are the encoder and the decoder.** The architecture assumes that both the generative model and the recognition model are neural networks (`architecture`): the prior and the decoder compute $P_\theta(x, z)$, and the recognition model computes $q_\psi(z \mid x)$. The theorems below are stated for the model at a given parameter value, not for a trained network, and they do not depend on the choice of network beyond that it is a function of its inputs.

**The objective is a surrogate for the marginal likelihood.** The architecture is trained by maximizing the [[Evidence lower bound|evidence lower bound]], not the marginal likelihood directly (`objective`). The bound equals the marginal likelihood only when the recognition model reaches the true posterior, so maximizing it is exact maximum likelihood only in that limit; the gap is the divergence of the recognition model from the true posterior. The algorithm that maximizes the bound by stochastic gradient ascent is the source's AEVB; it is part of the architecture's training, not of its definition.

**The recognition model is amortized.** The recognition model $q_\psi(z \mid x)$ is a single network that maps every observation to a distribution over the latent, rather than a separate inference per observation (`algorithm`). This is what makes the bound an estimator that can be optimized by stochastic gradient ascent over a dataset, and it is the source's contribution.

## Theory specific to it

**The posterior collapses if and only if the latent variable is not identifiable.** The central result about the architecture is an equivalence between two properties of the model at a given parameter value:

![[The posterior collapses if and only if the latent variable is not identifiable]]

The result is a statement about the model and the data, not about the training: it holds for the exact posterior and at any parameter value, and it says that collapse mainly arises from the model and the data, rather than from inference or optimization. It is the reason the [[Latent identifiable variational autoencoder (definition)|lidvae]] restricts the decoder to an injective likelihood: an injective likelihood is identifiable, so by this theorem its posterior cannot collapse.

**A nonlinear latent-variable model with an unconditional prior is not identifiable.** The architecture's prior is unconditional — it does not depend on an observed variable — and the following result says that such a model cannot identify its latents from the data:

![[Nonlinear latent-variable models with an unconditional prior are not identifiable]]

In [[khemakhem2020variational]] the prior is conditioned on an observed variable that varies its parameters enough, as in the [[Conditionally factorial latent-variable model|conditionally factorial latent-variable model]]; that is the assumption their identifiability result rests on. The general question of when the data determine a learned representation up to a simple transformation is the subject of the page [[Identifiability of learned representations]].

**The lidvae keeps its latents identifiable.** The [[Latent identifiable variational autoencoder (definition)|latent identifiable variational autoencoder]] replaces the decoder's arbitrary neural network with a composition of two Brenier maps and a full-column-rank matrix, which is injective; its latent variable is therefore identifiable and, by the equivalence above, its posterior does not collapse. The construction costs computation — the decoder is a gradient of a neural network, so its optimization needs gradients of gradients — but it keeps the model as flexible as the classical VAE ([[wang2023posterior]], Section 3).

**What the sources measure.** The empirical results of the architecture are runs of one estimator on subsampled datasets. [[kingma2014autoencoding]] compare the variational lower bound on MNIST and the Frey Face dataset against the wake-sleep algorithm, and estimate the marginal likelihood on MNIST against the wake-sleep algorithm and Monte Carlo EM (Section 5). [[wang2023posterior]] report that the lidvae mitigates posterior collapse on images and text, with a higher active-unit fraction, a larger posterior-prior divergence and a larger mutual information than the VAE and its variants on the image datasets, and generally so on text (Section 4). These are measurements at the scales and datasets of the cited papers; no result here says how the architecture behaves at a scale none of them tried.

## Open questions

The questions below are open for the variational autoencoder, as stated by the sources that raise them.

- **What does a trained model determine about the latent at a finite sample?** The identifiability results in the literature are statements about the model in the population: they say that enough data would single out the latents up to a transformation, not that a finite sample or a trained network does. The results embedded above are of a different kind: one is an equivalence at a given parameter value, the other says that no amount of data singles out the latents of a model with an unconditional prior. The gap between the population statement and a trained network is the subject of the page [[Identifiability of learned representations]].
- **How far is the bound from the marginal likelihood of a trained model?** The bound equals the marginal likelihood when the recognition model reaches the true posterior, and the source states no bound on the gap at a finite sample or a finite-capacity recognition model ([[kingma2014autoencoding]], Section 2.2).
- **When does a restrictive recognition model collapse a posterior that the exact one does not?** The equivalence of [[The posterior collapses if and only if the latent variable is not identifiable]] is for the exact posterior; the source notes that an overly restrictive variational family can collapse an approximate posterior that the exact one does not, and gives no characterization of when this happens ([[wang2023posterior]], Section 2).
- **Is injectivity of the likelihood enough to make the whole model identifiable?** The lidvae makes the latent identifiable, but that does not guarantee that its latents and parameters are jointly identifiable ([[wang2023posterior]], Section 5); whether a stronger constraint identifies the whole model is open.
