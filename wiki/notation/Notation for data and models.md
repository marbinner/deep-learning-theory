---
type: notation
summary: Symbols for the sizes of a learning problem, its data, and the model being trained.
---

## Sizes

- $n$ — the number of training examples.
- $d$ — the input dimension.
- $p$ — the number of trainable parameters.
- $N$ — the width of a hidden layer, or the number of features.
- $L$ — the depth: the number of layers.

## Data

- $x \in \mathbb{R}^d$ — an input.
- $y$ — a label.
- $X \in \mathbb{R}^{n \times d}$ — the matrix whose rows are the training inputs.
- $\Sigma$ — the covariance matrix of the inputs.
- $\mathcal{D}$ — the distribution of the data.
- $f_\star$ — the target function: what the labels are, up to noise.

## Models

- $\theta$ — all trainable parameters.
- $f(x; \theta)$ — the output of the model on input $x$.
- $W_l$ — the weight matrix of layer $l$.
- $l$ — the index of a layer, from $1$ to $L$.
- $\varphi$ — the activation function.
