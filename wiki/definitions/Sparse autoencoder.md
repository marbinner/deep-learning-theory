---
type: definition
kind: procedure
axis: algorithm
summary: A one-hidden-layer autoencoder with a ReLU encoder and a linear decoder, trained to reconstruct activation vectors from more latents than the vectors have dimensions under a sparsity penalty.
source: "[[templeton2024scaling]]"
locator: "Section 1.1"
review: draft
---

A **sparse autoencoder** is an autoencoder of activation vectors $x \in \mathbb{R}^d$ with $m > d$ latents and one hidden layer, defined by the encoder and decoder

$$z = \varphi\bigl(W^{(1)} x + b^{(1)}\bigr), \qquad \hat x = b^{(2)} + \sum_{i=1}^{m} z_i v_i ,$$

where $\varphi$ is the ReLU, $W^{(1)} \in \mathbb{R}^{m \times d}$ and $b^{(1)} \in \mathbb{R}^m$ are the weights and bias of the encoder, $b^{(2)} \in \mathbb{R}^d$ is the bias of the decoder, $z \in \mathbb{R}^m$ is the vector of feature activations, $\hat x$ is the reconstruction, and $v_i \in \mathbb{R}^d$ is the direction of feature $i$, a unit vector. The directions are the columns of a decoder weight matrix $W^{(2)} \in \mathbb{R}^{d \times m}$, normalized to unit length. It is trained on activation vectors by minimizing the reconstruction loss with a sparsity penalty on the feature activations,

$$\mathcal{L} = \mathbb{E}\bigl\lVert x - \hat x \bigr\rVert^2 + \lambda \sum_{i=1}^{m} z_i ,$$

over the weights and biases, where $\lambda \ge 0$ is the strength of the penalty. The number $m$ of latents is the dictionary size, and it is larger than $d$ because the dictionary is meant to be overcomplete; the penalty makes each $x$ use few of the $m$ directions, so that the reconstruction is a sparse sum of features. A variant keeps the $k$ largest latents and sets the rest to zero instead of penalizing their sum, and is called a $k$-sparse autoencoder.

```quote
As a preprocessing step we apply a scalar normalization to the model activations so their average squared L2 norm is the residual stream dimension, $D$. We denote the normalized activations as $\mathbf{x}\in\mathbb{R}^{D}$, and attempt to decompose this vector using $F$ features as follows:

$$\hat{\mathbf{x}}=\mathbf{b}^{\text{dec}}+\sum_{i=1}^{F}f_{i}(\mathbf{x})\mathbf{W}^{\text{dec}}_{\cdot,i}$$

where $W^{\text{dec}}\in\mathbb{R}^{D\times F}$ are the learned SAE decoder weights, $\mathbf{b}^{\text{dec}}\in\mathbb{R}^{D}$ are learned biases, and $f_{i}$ denotes the activity of feature i. Feature activations are given by the output of the encoder:

$$f_{i}(x)=\text{ReLU}\left(\mathbf{W}^{\text{enc}}_{i,\cdot}\cdot\mathbf{x}+b^{\text{enc}}_{i}\right)$$
```

> [!notation]
> - $z$ — the vector of feature activations of a sparse autoencoder, in $\mathbb{R}^m$; entry $z_i$ is the activation of feature $i$.
> - $v_i$ — the direction of feature $i$: column $i$ of the decoder weight matrix $W^{(2)}$, a unit vector in $\mathbb{R}^d$.

## Remarks

The source writes the activation vector as `\mathbf{x}`, its dimension as `D`, the number of features as `F`, the encoder weights and bias as `W^{\text{enc}}` and `b^{\text{enc}}`, the decoder weights and bias as `W^{\text{dec}}` and `\mathbf{b}^{\text{dec}}`, and the encoder output as `f_i(x)`; this note writes $x$, $d$, $m$, $W^{(1)}$, $b^{(1)}$, $W^{(2)}$, $b^{(2)}$ and $z_i$. The source also scales each term of the L1 penalty by the norm of the decoder column it multiplies, so that the unit-normalized columns are the feature directions; this note fixes those columns to be unit vectors from the start, which gives the same penalty up to that parameterization. [[gao2024scaling]] replace the penalty with a TopK activation, which keeps the $k$ largest latents and zeroes the rest; the page [[Sparse autoencoders]] treats the two as one procedure with two training rules. A sparse autoencoder is the weak form of [[Sparse dictionary learning]] that is trained by gradient descent rather than by an iterative dictionary-learning algorithm.