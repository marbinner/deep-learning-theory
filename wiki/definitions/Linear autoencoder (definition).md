---
type: definition
kind: object
summary: A two-layer linear network with a bottleneck of m units, trained to minimize the squared error between its input and its reconstruction of it.
source: "[[kunin2019landscapes]]"
locator: "Section 1"
axis: architecture
models: ["[[Linear autoencoder]]"]
review: draft
---

A **linear autoencoder** is the two-layer network that maps an input $x \in \mathbb{R}^d$ to the reconstruction

$$\hat{x} = W^{(2)} W^{(1)} x , \qquad W^{(1)} \in \mathbb{R}^{m \times d}, \quad W^{(2)} \in \mathbb{R}^{d \times m},$$

with $m \le \min(n, d)$, no biases and the identity activation in both layers, trained on the data matrix $X \in \mathbb{R}^{n \times d}$, whose rows are the $n$ training inputs, to minimize the squared reconstruction error

$$\mathcal{L}(W^{(1)}, W^{(2)}) = \lVert X - W^{(2)} W^{(1)} X \rVert_{\mathrm{F}}^2 .$$

The source names the two layers by what they do in a general autoencoder: the encoder maps the input to its latent representation, and the decoder maps that latent representation to the reconstruction (quoting the source: "the latter maps the latent representation $f(x_{i})$ to the reconstruction $\hat{x}_{i}=g(f(x_{i}))$", where $g$ is the decoder). In this model the decoder is the layer $W^{(2)}$, mapping the latent coordinates $W^{(1)} x$ back to $\mathbb{R}^d$, and the encoder is the layer $W^{(1)}$: this is this wiki's reading of the source's encoder–decoder split, not a separate statement of the source. The bottleneck $m$ is the number of latent coordinates kept, and $m \le \min(n, d)$ is the bound the source assumes for its theorems.

```quote
An autoencoder consists of an encoder $f:\mathbb{R}^{m}\to\mathbb{R}^{k}$ and decoder $g:\mathbb{R}^{k}\to\mathbb{R}^{m}$; the latter maps the latent representation $f(x_{i})$ to the reconstruction $\hat{x}_{i}=g(f(x_{i}))$ (Goodfellow et al., 2016). [...] When the activations of the network are the identity, the model class reduces to that of one encoder layer $W_{1}\in\mathbb{R}^{k\times m}$ and one decoder layer $W_{2}\in\mathbb{R}^{m\times k}$. We refer to this model as a linear autoencoder (LAE) with loss function defined by
```

> [!notation]
> - $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm: the Euclidean norm of the entries of a matrix.
> - $g$ — the decoder of the general autoencoder of the source's definition; in the linear case it is the layer $W^{(2)}$, and $f$, the encoder, is the layer $W^{(1)}$.

## Remarks

- The source writes the data matrix with one column per example and its layers as `W_1` (the encoder) and `W_2` (the decoder); this wiki writes the data matrix with one row per example, so the source's `X` is this wiki's $X^\top$, and its `W_1`, `W_2` are $W^{(1)}$, $W^{(2)}$ here. Its `m` is this wiki's $d$ and its `k` is this wiki's $m$.
- Biases may be included: at the optimal bias parameters the loss of a linear autoencoder with biases equals the loss of the bias-free autoencoder on the mean-centered data ([[kunin2019landscapes]], Appendix A: at the optimal bias parameters the loss with the biases is equivalent to the loss on the mean-centered data; [[plaut2018principal]], Section II-G, reporting Bourlard & Kamp 1988). This definition states the bias-free form on mean-centered data, which is the form the sources' results are about.
- The training target of every example is the example itself, so the model needs no labels and is trained without supervision.
- The model is a [[Two-layer linear network (definition)|two-layer linear network]] fitted to reconstruct its own input; the general form of fitting a matrix through a product of factors, on measurements of a target matrix other than the input itself, is [[Matrix factorization (definition)|matrix factorization]].
