---
type: assumption
summary: "Observed token coordinates are conditionally Gaussian given a shared latent variable that affects all of them, with sparse direct dependencies among observed coordinates and full-rank conditional covariance given the latent variable."
axis: data
source: "[[zhang2021inductive]]"
locator: "Section 4.1 and Proposition 1"
review: draft
---

A sequence of length $T$ has observed coordinates $u_1,\dots,u_T$ and a shared latent variable $z\in\mathbb R^q$. All observed coordinates depend on $z$, there are sparse direct dependencies among the observed coordinates, and for a linear map $A$ and covariances $\Gamma$ and $\Sigma$,

$$z\sim\mathcal{N}(0,\Gamma),\qquad u\mid z\sim\mathcal{N}(Az,\Sigma),$$

where $u=(u_1,\dots,u_T)^\top$ and $\Sigma$ is the conditional covariance matrix of the observed coordinates given $z$, which is full rank.

```quote
Let ${\mathbf{X}}=[{\mathbf{x}}_{1},\ldots,{\mathbf{x}}_{L}]\in\mathbb{R}^{L}$ represent an input sequence where each of its coordinates ${\mathbf{x}}_{i}$ represents a token, and ${\mathbf{Z}}\in\mathbb{R}^{k}$ be a latent variable that controls the sequence generation process. We assume that all coordinates of ${\mathbf{X}}$ are dependent on the latent variable ${\mathbf{Z}}$, and there are sparse dependencies among the observed variables (Figure 4). In other words, we can write ${\mathbf{Z}}\sim\mathsf{N}(0,\Sigma_{{\mathbf{Z}}{\mathbf{Z}}})$ and ${\mathbf{X}}\sim\mathsf{N}(A{\mathbf{Z}},\Sigma_{{\mathbf{X}}{\mathbf{X}}})$. [...] Assuming that $\Sigma_{{\mathbf{X}}{\mathbf{X}}}$ is full rank,
```

> [!notation]
> - $u$ — the vector of observed coordinates; $u_a$ is the coordinate at position $a$, a token.
> - $T$ — the length of the sequence, its number of token coordinates.
> - $z$ — the shared latent variable vector in $\mathbb{R}^q$.
> - $q$ — the dimension of the shared latent variable.
> - $A$ — the linear map from the latent variable to the observed coordinates.
> - $\Gamma$ — the covariance matrix of the shared latent variable.
> - $a$ — index over positions, from $1$ to $T$.

## Remarks

- The source writes the observed distribution as `{\mathbf{X}}\sim\mathsf{N}(A{\mathbf{Z}},\Sigma_{{\mathbf{X}}{\mathbf{X}}})`, with the mean depending on the latent variable; the statement above writes the conditional law given $z$ explicitly. The source's conditional covariance `\Sigma_{{\mathbf{X}}{\mathbf{X}}}` is the wiki's $\Sigma$, while the latent covariance $\Gamma$ is written `\Sigma_{{\mathbf{Z}}{\mathbf{Z}}}` in the source.
- Full rank of the conditional covariance is assumed in Proposition 1 of the source and is included here because the statements below use it.
- The source interprets $z$ as shared semantic information such as a topic, and the conditional covariance $\Sigma$ as syntactic dependencies among tokens.
