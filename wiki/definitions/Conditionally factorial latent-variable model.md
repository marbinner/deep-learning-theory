---
type: definition
kind: object
summary: An observation is an injective nonlinear image of latent variables plus noise, and the latents have a factorized exponential-family distribution whose parameters depend on an observed auxiliary variable.
axis: [data, architecture]
source: "[[khemakhem2020variational]]"
locator: "Section 3.1, Eqs. (5)–(7)"
review: draft
---

A **conditionally factorial latent-variable model** has an observed variable $x \in \mathbb{R}^d$, an observed auxiliary variable $u$, a latent variable $z \in \mathbb{R}^r$ with $r \leq d$, and a mixing function $g : \mathbb{R}^r \to \mathbb{R}^d$. An observation is generated as

$$x = g(z) + \varepsilon,$$

where the noise $\varepsilon$ is independent of $z$ and its density is a fixed function, and the mixing function $g$ is injective and otherwise arbitrary. The prior on the latent variable is conditionally factorial: given $u$, each component $z_i$ has a univariate exponential-family distribution, so that

$$\rho(z \mid u) = \prod_{i=1}^{r} \frac{Q_i(z_i)}{Z_i(u)} \exp\left[\sum_{j=1}^{k} T_{i,j}(z_i)\, \nu_{i,j}(u)\right],$$

where $Q_i$ is the base measure, $Z_i(u)$ the normalizing constant, $T_{i,j}$ the $j$-th sufficient statistic of the $i$-th component, and $\nu_{i,j}(u)$ its parameter at the auxiliary value $u$. The parameters of the model are the mixing function, the sufficient statistics and the parameter maps, $\theta = (g, T, \nu)$.

```quote
Formally, let $\mathbf{x}\in\mathbb{R}^{d}$, and $\mathbf{u}\in\mathbb{R}^{m}$ be two observed random variables, and $\mathbf{z}\in\mathbb{R}^{n}$ (lower-dimensional, $n\leq d$) a latent variable. Let $\bm{\theta}=(\mathbf{f},\mathbf{T},\bm{\lambda})$ be the parameters of the following conditional generative model: $$p_{\bm{\theta}}(\mathbf{x},\mathbf{z}|\mathbf{u})=p_{\mathbf{f}}(\mathbf{x}|\mathbf{z})p_{\mathbf{T},\bm{\lambda}}(\mathbf{z}|\mathbf{u})$$ (5) where we first define: $$p_{\mathbf{f}}(\mathbf{x}|\mathbf{z})=p_{\bm{\varepsilon}}(\mathbf{x}-\mathbf{f}(\mathbf{z}))$$ (6) which means that the value of $\mathbf{x}$ can be decomposed as $\mathbf{x}=\mathbf{f}(\mathbf{z})+\bm{\varepsilon}$ where $\bm{\varepsilon}$ is an independent noise variable with probability density function $p_{\bm{\varepsilon}}(\bm{\varepsilon})$, i.e. $\bm{\varepsilon}$ is independent of $\mathbf{z}$ or $\mathbf{f}$. We assume that the function $\mathbf{f}:\mathbb{R}^{n}\rightarrow\mathbb{R}^{d}$ is injective; but apart from injectivity it can be an arbitrarily complicated nonlinear function. [...] The prior on the latent variables $p_{\bm{\theta}}(\mathbf{z}|\mathbf{u})$ is assumed to be conditionally factorial, where each element of $z_{i}\in\mathbf{z}$ has a univariate exponential family distribution given conditioning variable $\mathbf{u}$.
```

> [!notation]
> - $u$ — the observed auxiliary variable, such as a time index or a class label.
> - $z$ — the latent variable.
> - $r$ — the dimension of the latent space.
> - $g$ — the transformation from the latent space to the observation space.
> - $\varepsilon$ — the observation noise.
> - $\rho$ — the density of the latent prior at a given value of the auxiliary variable.
> - $T_{i,j}$ — the $j$-th sufficient statistic of the $i$-th latent component.
> - $\nu_{i,j}$ — the parameter of that statistic, a function of the auxiliary variable. The source writes `\lambda`, which this wiki uses for the strength of a penalty.
> - $Q_i$ — the base measure of the $i$-th latent component.
> - $Z_i$ — the normalizing constant of the $i$-th latent component at a given auxiliary value.

## Remarks

The definition fixes two parts of the setup. The distribution of the observations given the latents, and the prior on the latents, are the `data`; the class of mixing functions, which are injective and otherwise arbitrary, is the `architecture`. The source writes the number of latent dimensions as `n`, the auxiliary variable as `u` and the mixing function as `f`, and this wiki translates them to $r$, $u$ and $g$.

The paper's model is the one that its identifiable VAE, the iVAE, is built to estimate, but the definition is of the generative model alone: the source says that its identifiability results apply to any consistent estimator of it, not only to a variational autoencoder.
