---
type: definition
kind: object
summary: "A variational autoencoder whose decoder likelihood is a composition of two Brenier maps and a full-column-rank matrix, which is injective, so that its latent variable is identifiable and its posterior does not collapse."
axis: architecture
source: "[[wang2023posterior]]"
locator: "Definition 3"
review: draft
---

A **latent identifiable variational autoencoder** (lidvae) is a variational autoencoder whose generative model replaces the decoder's arbitrary neural network with an injective one. An observation $x_i \in \mathbb{R}^D$ is generated from an $M$-dimensional latent variable $z_i$ (discrete or continuous) by

$$z_i \sim P(z_i), \qquad x_i \mid z_i \sim \mathrm{EF}\bigl(x_i \mid g_{2,\theta}\bigl(\beta^\top g_{1,\theta}(z_i)\bigr)\bigr),$$

where $\mathrm{EF}$ is an exponential-family likelihood, $g_{1,\theta} : \mathbb{R}^M \to \mathbb{R}^M$ and $g_{2,\theta} : \mathbb{R}^D \to \mathbb{R}^D$ are two continuous Brenier maps, and $\beta$ is an $M \times D$ matrix with $D \ge M$ whose main diagonal entries are one and whose other entries are zero, so that $\beta^\top$ has full column rank. The parameters of the model are $\theta = (g_{1,\theta}, g_{2,\theta})$. The Brenier maps are gradients of input-convex neural networks, which are guaranteed bijective, and the exponential-family likelihood is injective in its parameter, so the composition $g_{2,\theta}(\beta^\top g_{1,\theta}(\cdot))$ is injective and the likelihood $P(x_i \mid z_i; \theta)$ is injective in $z_i$; by [[Identifiability of a model]] the latent $z_i$ is then identifiable, and by [[The posterior collapses if and only if the latent variable is not identifiable]] its posterior does not collapse. Inference is the classical evidence lower bound maximization of the [[Variational autoencoder (definition)|variational autoencoder]], with no special objective; the price is the computational cost of gradients of gradients.

```quote
#### Definition 3 ( Latent-identifiable VAE (lidvae) via Brenier maps) .

An lidvae via Brenier maps generates a $D$-dimensional datapoint $x_{i},\in\{1,\ldots,n\}$ by:

$\displaystyle z_{i}\sim p(z_{i}),\qquad x_{i}\,|\,z_{i}\sim\mathrm{EF}(x_{i}\,|\,g_{2,\theta}(\beta^{\top}\,g_{1,\theta}(z_{i}))),$

(7)

where $\mathrm{EF}$ stands for exponential family distributions; $z_{i}$ is a $K$-dimensional latent variable, discrete or continuous. The parameters of the model are $\theta\penalty\ =\penalty\ (g_{1,\theta},g_{2,\theta})$, where $g_{1,\theta}:\mathbb{R}^{K}\rightarrow\mathbb{R}^{K}$ and $g_{2,\theta}:\mathbb{R}^{D}\rightarrow\mathbb{R}^{D}$ are two continuous Brenier maps. The matrix $\beta$ is a $K\times D$-dimensional matrix $(D\geq K)$ with all the main diagonal entries being one and all other entries being zero.
```

> [!notation]
> - $P$ — the prior density on the latent variable $z_i$. The source writes `p`; this wiki reserves the letter `p` for the number of trainable parameters.
> - $z_i$ — the latent variable of observation $i$.
> - $D$ — the dimension of the observation $x_i$.
> - $M$ — the dimension of the latent variable $z_i$. The source writes `K`; this wiki reserves $K$ for a kernel.
> - $\mathrm{EF}$ — an exponential-family likelihood: a distribution whose density is injective in its natural parameter. The source writes `EF`.
> - $g$ — the Brenier maps of the decoder: $g_{1,\theta} : \mathbb{R}^M \to \mathbb{R}^M$ and $g_{2,\theta} : \mathbb{R}^D \to \mathbb{R}^D$ are gradients of input-convex neural networks, hence continuous and bijective. The source writes `g_{1,\theta}` and `g_{2,\theta}`.
> - $\beta$ — the $M \times D$ selection matrix with unit diagonal and zero off-diagonal, so that $\beta^\top$ has full column rank. The source writes `beta`.

## Remarks

- The lidvae differs from the [[Variational autoencoder (definition)|variational autoencoder]] only in the parameter constraint on its decoder: the arbitrary decoder function of the classical VAE is replaced by the injective composition $g_{2,\theta}(\beta^\top g_{1,\theta}(\cdot))$ ([[wang2023posterior]], Section 3.1).
- Despite the injective likelihood, the lidvae is as flexible as the VAE: Brenier maps can carry any non-atomic distribution in $\mathbb{R}^D$ to any other, and the input-convex-network parameterization is a universal approximator of Brenier maps, so for any VAE-generated data distribution there is an lidvae that generates the same one ([[wang2023posterior]], Proposition 2).
- The source writes the prior `p(z_i)` and the likelihood `EF(...)`; this wiki writes $P(z_i)$ and $\mathrm{EF}(\cdot)$, and keeps the source's $g_{1,\theta}$, $g_{2,\theta}$ and $\beta$.
- Injectivity of the likelihood buys identifiability of the latent variable $z_i$, not of the whole model: injectivity does not guarantee that the lidvae's latents and parameters are jointly identifiable ([[wang2023posterior]], Section 5).
