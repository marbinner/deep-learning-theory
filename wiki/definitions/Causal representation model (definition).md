---
type: definition
kind: object
summary: Observations are an injective image of latent variables, with observational data and data under interventions on a latent coordinate.
axis: [data, architecture]
source: "[[ahuja2023interventional]]"
locator: "Section 3, Eqs. (1)–(3)"
review: draft
---

A **causal representation model** consists of a latent variable $z \in \mathbb{R}^r$ and an injective decoder $g : \mathbb{R}^r \to \mathbb{R}^d$ that renders an observation $x \in \mathbb{R}^d$ as $x = g(z)$. Observational data are drawn with $z$ from a distribution $\mathbb{P}_z$; interventional data with $z$ from a distribution $\mathbb{P}^{(i)}_z$ under an intervention on the coordinate $z_i$. Let $\mathcal{Z}$ and $\mathcal{Z}^{(i)}$ be the supports of these two latent distributions, so the supports of the observations are $\mathcal{X} = g(\mathcal{Z})$ and $\mathcal{X}^{(i)} = g(\mathcal{Z}^{(i)})$. An encoder $\psi$ maps an observation to a representation $\hat z = \psi(x)$, and a pair $(\psi, h)$ of an encoder and a decoder $h$ that satisfies $h \circ \psi(x) = x$ on the observational and interventional supports is an autoencoder.

```quote
Causal representation learning aims to identify latent variables from high-dimensional observations. Begin with a data-generating process where some high-dimensional observations $x\in\mathbb{R}^{n}$ are generated from some latent variables $z\in\mathbb{R}^{d}$. We consider the task of identifying latent $z$ assuming access to both observational and interventional datasets: the observational data is drawn from $\displaystyle z\sim\mathbb{P}_{Z};\qquad x\leftarrow g(z),$ (1) where the latent $z$ is sampled from the distribution $\mathbb{P}_{Z}$ and $x$ is the observed data point rendered from the underlying latent $z$ via an injective decoder $g:\mathbb{R}^{d}\rightarrow\mathbb{R}^{n}$. The interventional data is drawn from a similar distribution except the latent $z$ is drawn from $\mathbb{P}^{(i)}_{Z}$, namely the distribution of $z$ under intervention on $z_{i}$: $\displaystyle z\sim\mathbb{P}_{Z}^{(i)};\qquad x\leftarrow g(z).$ (2) [...] The goal of causal representation learning is provable representation identification, i.e. to learn an encoder function, which takes in the observation $x$ as input and provably output its underlying true latent $z$. In practice, such an encoder is often learned via solving a reconstruction identity, $\displaystyle h\circ f(x)=x\qquad\forall x\in\mathcal{X}\cup\mathcal{X}^{(i)},$ (3) where $f:\mathbb{R}^{n}\rightarrow\mathbb{R}^{d}$ and $h:\mathbb{R}^{d}\rightarrow\mathbb{R}^{n}$ are a pair of encoder and decoder, which need to jointly satisfy Eq. 3.
```

> [!notation]
> - $z$ — the latent variable, a vector in $\mathbb{R}^r$.
> - $r$ — the number of dimensions of the latent variable.
> - $g$ — the injective decoder from the latent space to the observation space.
> - $\psi$ — the encoder of an autoencoder, from the observation space to the latent space.
> - $h$ — the decoder of an autoencoder, from the latent space to the observation space.
> - $\mathcal{Z}$ — the support of the latent distribution in the observational data.

## Remarks

The definition fixes two parts of the setup. The observation is generated from latents without noise through the decoder, and the latent distribution together with its interventional versions is the `data`; the decoder $g$ is the `architecture` because it is the function class that renders observations. The source writes the observation dimension as `n` and the latent dimension as `d`, whereas this wiki writes $d$ for the input dimension and $r$ for the latent dimension; it writes the encoder as `f`, which this wiki writes $\psi$ because $f$ is the output of a model in the wiki's notation, and it writes the decoder of an autoencoder as `h`, which this note keeps. The support $\mathcal{X}$ is the input support of the wiki's [[Notation]].

The definition is the setup of Section 3 of the source. The source's Theorem 4.4 and Theorem 5.3 are statements about an autoencoder that solves the reconstruction identity on these supports.
