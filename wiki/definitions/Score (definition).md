---
type: definition
kind: quantity
aliases: [Score function, Stein score]
summary: The gradient of the log-density of a distribution with respect to its input, a vector field that points towards higher density and does not depend on the normalization constant.
source: "[[song2019generative]]"
locator: "Section 2"
review: draft
---

The **score** of a probability density $q$ on $\mathbb{R}^d$ is the vector field

$$s(x) = \nabla_x \log q(x),$$

the gradient of the logarithm of the density with respect to its input. It points in the direction where the log-density grows the fastest, and because the logarithm turns the density's normalization constant into an additive term, the score does not depend on that constant: a density known only up to a constant has a well-defined score ([[karras2022elucidating]], Section 2).

> [!notation]
> - $s$ — the score of a density: the map $x \mapsto \nabla_x \log q(x)$.
> - $q$ — the density whose score is taken: the data distribution, a noise-perturbed data distribution, the marginal of the forward diffusion process at a diffusion time, or the forward process and its transition kernels.
> - $c$ — the normalization constant of the density: $q(x) = c \, \tilde q(x)$ with $\tilde q$ known pointwise, as in an unnormalized model.
> - $\mu_0$ — the mean of a Gaussian density, in the example of the Remarks.

```quote
We define the score of a probability density $p(\mathbf{x})$ to be $\nabla_{\mathbf{x}}\log p(\mathbf{x})$. The score network $\mathbf{s}_{\boldsymbol{\theta}}:\mathbb{R}^{D}\rightarrow\mathbb{R}^{D}$ is a neural network parameterized by ${\boldsymbol{\theta}}$, which will be trained to approximate the score of $p_{\text{data}}(\mathbf{x})$.
```

## Remarks

- The source writes the score of the data distribution as `$\nabla_{\mathbf{x}}\log p_{\text{data}}(\mathbf{x})$` and its score network as `$\mathbf{s}_{\boldsymbol{\theta}}$`; this wiki's symbol for the input is $x$, and the score itself is written $s(x)$ here. The score network of the sources is the score model of [[Diffusion models]]: a neural network $s_\theta(x, t)$ trained by [[Score matching]].
- The score is the object that [[Score matching]] estimates and that annealed Langevin dynamics samples from: with the score of a density known, Langevin dynamics has an invariant distribution equal to that density, so a trained score network turns into a sampler. This is the whole of the score-based framework that [[Diffusion models]] extend.
- For a Gaussian density with mean $\mu_0$ and covariance $\sigma^2 I$ the score is $(\mu_0 - x)/\sigma^2$, linear in $x$.
- On data supported on a low-dimensional manifold the score is undefined in the ambient space, which is the first difficulty that [[song2019generative]] name under the manifold hypothesis and the reason diffusion models perturb the data with noise before estimating a score.