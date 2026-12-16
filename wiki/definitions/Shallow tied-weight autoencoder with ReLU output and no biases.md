---
type: definition
kind: object
summary: A shallow autoencoder with one hidden layer, tied encoder and decoder weights, a ReLU output, and no biases.
axis: architecture
source: "[[lecomte2023causes]]"
locator: "Section 2.1"
review: draft
---

A **shallow tied-weight autoencoder** with a ReLU output and no biases is a shallow nonlinear autoencoder with $N$ features, one hidden layer of width $m$, tied encoder and decoder weights $A \in \mathbb{R}^{N \times m}$, and the rectified activation $\varphi$ on the output layer, with no biases anywhere. Its output on an input $x \in \mathbb{R}^N$ is $\varphi(AA^\top x)$.

```quote
We consider a model similar to the one in (Elhage et al., 2022). It is a shallow nonlinear autoencoder with $n$ features (inputs or outputs), a weight tying between the encoder and the decoder (let $W\in\mathbb{R}^{n\times m}$ be those weights), uses a single hidden layer of size $m$ with $l_{1}$ regularization of parameter $\lambda$ on the activations, has a ReLU on the output layer with no biases anywhere, and is trained with the $n$ standard basis vectors as data (so that the “features” are just individual input coordinates): that is, the input/output data pairs are $(e_{i},e_{i})$ for $i\in[n]$, where $e_{i}\in\mathbb{R}^{n}$ is the $i^{\mathrm{th}}$ basis vector. The shallow nonlinear autoencoder’s output is computed as $y\coloneqq\ReLU\mathopen{}\left(WW^{\mathsf{T}}x\right)$.
```

> [!notation]
> - $A$ — the tied encoder and decoder weight matrix of the auxiliary autoencoder.
> - $N$ — the number of features.

## Remarks

The source writes `W` for the weight matrix and `n` for the number of features; this note writes $A$ and $N$. The noise model of Section 3.1 keeps this architecture and adds noise to the hidden layer ([[Squared reconstruction error with symmetric hidden-layer noise and no l1 penalty]]).
