---
type: definition
kind: object
summary: A one-hidden-layer network that reconstructs an activation vector through a sparse combination of dictionary directions.
axis: [architecture, objective]
source: "[[chanin2024absorption]]"
locator: "Section 2, Background"
review: draft
---

A **sparse autoencoder** is a network with one hidden layer that reconstructs an activation vector through a sparse combination of directions. With an input activation $a \in \mathbb{R}^{d}$, encoder matrix $W_{\mathrm{enc}} \in \mathbb{R}^{m \times d}$, decoder matrix $W_{\mathrm{dec}} \in \mathbb{R}^{d \times m}$ and biases $b_{\mathrm{enc}}$ and $b_{\mathrm{dec}}$, it computes the latent activations and the reconstruction

$$z = \varphi(W_{\mathrm{enc}} a + b_{\mathrm{enc}}), \qquad \hat a = W_{\mathrm{dec}} z + b_{\mathrm{dec}},$$

and is trained to minimize the reconstruction error plus a term that makes $z$ sparse: either a penalty $\lambda \lVert z \rVert_1$ on the latent activations, or a constraint that at most a fixed number of entries of $z$ are nonzero. The rows of $W_{\mathrm{enc}}$ are the encoder directions and the columns of $W_{\mathrm{dec}}$ the decoder directions; a column of $W_{\mathrm{dec}}$ is a direction in activation space, and the columns together are the dictionary.

In the language-model sparse autoencoders of the source the hidden layer is wider than the input, $m > d$, so the dictionary is overcomplete. The toy model of its Section 3 has four latents for an activation of dimension 50, so $m < d$ there.

```quote
An SAE consists of an encoder, $W_{enc}$, a decoder, $W_{dec}$, and corresponding biases $b_{enc}$ and $b_{dec}$. The SAE has a nonlinearity, $\sigma$, typically a ReLU (or variant such as JumpReLU [29]). [...] SAEs attempt to reconstruct input activations by projecting into an overcomplete basis using a sparsity-inducing loss term (typically $L1$ loss), or a certain number of non-zero latents ($L0$) on the hidden activations.
```

> [!notation]
> - $a$ — the input activation vector that the sparse autoencoder reconstructs, in $\mathbb{R}^d$.
> - $z$ — the vector of latent activations, in $\mathbb{R}^m$: the coefficients of the dictionary directions in the reconstruction.
> - $\hat a$ — the reconstruction of the input activation.
> - $W_{\mathrm{enc}}$ — the encoder matrix, which maps an input activation to the latent activations.
> - $W_{\mathrm{dec}}$ — the decoder matrix, whose columns are the directions of the dictionary.
> - $b_{\mathrm{enc}}$ — the encoder bias vector.
> - $b_{\mathrm{dec}}$ — the decoder bias vector.

## Remarks

The source writes `f` for the vector of latent activations and `\sigma` for the activation function; this page writes $z$, because $f$ is the function a model computes, and $\varphi$, as the wiki's notation does. The source writes `a` and `\hat{a}` for the input activation and its reconstruction, which this page keeps.

A sparse autoencoder is trained on activation vectors of another model, not on its labels: its target is the input activation itself, which is the condition [[The sparse autoencoder reconstructs its input activation]]. The dictionary is overcomplete, so the directions of different latents need not be orthogonal.
