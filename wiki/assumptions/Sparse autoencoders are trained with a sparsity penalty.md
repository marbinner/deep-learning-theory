---
type: assumption
axis: objective
summary: A sparse autoencoder is trained to reconstruct activations while keeping few latents active, with an L1 penalty, a TopK mask or another sparsity penalty.
source: "[[karvonen2025saebench]]"
locator: "Sections 2.1 and 3.2.1"
review: draft
---

A **sparse autoencoder** has an encoder that maps an activation $x \in \mathbb{R}^d$ to a hidden vector $z \in \mathbb{R}^m$ with $m > d$, and a decoder that maps $z$ back to a reconstruction $\hat x \in \mathbb{R}^d$. It is trained to minimize the mean squared error between $x$ and $\hat x$ together with a penalty that keeps few entries of $z$ nonzero: an $\ell_1$ penalty on $z$, a TopK mask that keeps the $k$ largest entries, or another sparsity penalty. The number of nonzero entries of $z$ is the number of active latents.

```quote
The main training objective of sparse autoencoders is to learn sparse representations that accurately reconstruct the input. Sparsity is quantified by the $L_{0}$ norm and often approximated by an $L_{1}$ norm training objective or enforced by a TopK mask.
```

> [!notation]
> - $z$ — the hidden vector of latent activations of the sparse autoencoder.
> - $\hat x$ — the reconstruction of the activation $x$ produced by the sparse autoencoder.

## Remarks

The source writes the hidden vector as `h` and the reconstruction as `\hat{x}`; this page writes $z$ for the hidden vector, the letter of the sparse-coding literature. The encoder and decoder are linear maps followed by the activation or the mask, and the decoder directions are usually constrained to have unit norm; the source gives those details in its Section 2.1. The condition fixes the objective, not the optimizer or the initialization.
