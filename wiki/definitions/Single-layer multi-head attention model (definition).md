---
type: definition
kind: object
axis: architecture
summary: A one-layer multi-head attention module that reads a context of tokens and a query vector, combines the heads with a projection and readout, and outputs a label vector.
source: "[[mahdavi2024memorization]]"
locator: "Section 3, Eqs. (1)-(6)"
review: draft
---

A **single-layer multi-head attention model** is the model of [[mahdavi2024memorization]], Section 3: one multi-head attention layer as [[Multi-head attention]] defines it, with $h$ heads of head dimension $E$, followed by a projection that concatenates the head outputs and a linear readout to the output. An input example is a context of $T$ tokens in $\mathbb{R}^d$ (a matrix with $T$ rows) together with a query vector in $\mathbb{R}^d$; each head computes attention weights over the context from the product of keys and the query, forms a convex combination of the context tokens, maps it through its value matrix, and the concatenated head outputs are projected and read out. There is no feed-forward block, no layer normalization and no residual connection unless one is added; the source states that its main theorem also holds with a skip connection (Remark 2 and Appendix C).

```quote
We study a single-layer multi-head Attention (MHA) mechanism.
An MHA layer $\mathcal{A}$ with $H$ heads consists of three sets of matrices ${\bm{W}_{K}}_{h},{\bm{W}_{Q}}_{h}\in\mathbb{R}^{{d}\times{d_{\text{h}}}},{\bm{W}_{V}}_{h}\in\mathbb{R}^{{d}\times{d_{v}}}$ for each head $h\in[H]$, one weight matrix ${\bm{W}_{O}}\in\mathbb{R}^{H{d_{v}}\times{d}}$ to combine the outputs of different heads, and finally, a read-out weight matrix ${\bm{W}_{D}}\in\mathbb{R}^{d\times{d_{\text{out}}}}$ to get the final model’s output.
We denote the entire set of parameters as ${\bm{\mathcal{W}}}=\{\{{\bm{W}_{Q}}_{h},{\bm{W}_{K}}_{h},{\bm{W}_{V}}_{h}\}_{h=1}^{H},{\bm{W}_{O}},{\bm{W}_{D}}\}$.
An input example to the MHA model consists of (i) a key matrix $\bm{E}=\begin{bmatrix}{\bm{e}}_{1}^{\top};{\bm{e}}_{2}^{\top};\dots;{\bm{e}}_{n}^{\top}\end{bmatrix}\in\mathbb{R}^{n\times{d}}$ containing $n$ tokens, and, (ii) a query vector ${\bm{e}}\in\mathbb{R}^{{d}}$.
```

> [!notation]
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.
> - $E$ — the head dimension of a multi-head attention layer; the source writes it `d_h`.

## Remarks

- The source separates the projection that combines the heads from the readout that produces the output; the output dimension may be smaller than the value dimension, and is one for a scalar label.
- When the query vector is itself one of the context tokens the model is a self-attention layer; otherwise it is a form of cross-attention. The source imposes no restriction on which of the two it is.
- The source writes `n` for the context length and `T` for the number of training examples. This wiki uses $T$ for the context length and $n$ for the number of training examples.
