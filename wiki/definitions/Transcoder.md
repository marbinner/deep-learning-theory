---
type: definition
kind: object
axis: architecture
summary: A wide, sparsely activating network with one hidden layer, trained to reproduce the output of one MLP sublayer from its input.
source: "[[dunefsky2024transcoders]]"
locator: "Section 3.1, Equations 3 to 5"
review: draft
---

A **transcoder** for an MLP sublayer of a transformer is a network with one hidden layer, wider than the sublayer, that reproduces the output of the sublayer from its input. With $x$ the input to the sublayer, it computes

$$z(x) = \operatorname{ReLU}(W x + b), \qquad \operatorname{TC}(x) = U z(x) + c,$$

where $z(x) \in \mathbb{R}^m$ is the vector of feature activations, $W$ the encoder matrix, $U$ the decoder matrix, and $b$ and $c$ the two biases. The $i$-th row of $W$ is the encoder vector of feature $i$, the $i$-th column of $U$ its decoder vector, and $z_i(x)$ its activation. It is trained on inputs at which the sublayer is evaluated, by minimizing

$$\lVert \operatorname{MLP}(x) - \operatorname{TC}(x) \rVert^2 + \lambda \lVert z(x) \rVert_1 ,$$

so that the output of the sublayer is reconstructed as a sparse sum of decoder vectors. The dictionary of a transcoder is its $m$ features; replacing the sublayer by the transcoder turns the network into a replacement model whose MLP sublayers are sparse and linear in their features.

```quote
Transcoders aim to learn a “sparsified” approximation of an MLP sublayer: they approximate the output of an MLP sublayer as a sparse linear combination of feature vectors. Formally, the transcoder architecture can be expressed as [...] where $\mathbf{x}$ is the input to the MLP sublayer, [...] $d_{\text{features}}$ is the number of feature vectors in the transcoder, and $d_{\text{model}}$ is the dimensionality of the MLP input activations. Usually, $d_{\text{features}}$ is far greater than $d_{\text{model}}$.
```

> [!notation]
> - $\operatorname{ReLU}$ — the rectifier, applied to each entry: the negative entries become zero.
> - $\operatorname{TC}$ — the transcoder as a function of the input to the sublayer.
> - $\operatorname{MLP}$ — the MLP sublayer that the transcoder approximates, as a function of its input.
> - $z(x)$ — the vector of feature activations of a transcoder, in $\mathbb{R}^m$.
> - $U$ — the decoder matrix of a transcoder, in $\mathbb{R}^{d \times m}$.
> - $c$ — the decoder bias of a transcoder, in $\mathbb{R}^d$.
> - $u_i$ — the decoder vector of feature $i$, the $i$-th column of $U$.

## Remarks

- The source writes `d_model` for $d$ and `d_features` for $m$, `W_enc` and `W_dec` for $W$ and $U$, `b_enc` and `b_dec` for $b$ and $c$, and `z_TC(x)` for $z(x)$. Its $d_{\text{model}}$ is the dimension of the MLP input, which is the residual stream.
- A transcoder is trained for one MLP sublayer at a time, and the paper trains one for each layer it studies. A transcoder is an autoencoder whose reconstruction target is the sublayer's output rather than its input.
- The source says the idea of a transcoder was proposed but not explored before its own work.
