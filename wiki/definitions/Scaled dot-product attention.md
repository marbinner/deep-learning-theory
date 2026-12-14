---
type: definition
kind: procedure
aliases: [Attention, Scaled dot-product attention (definition)]
summary: One attention layer maps queries, keys and values packed into matrices to softmax-weighted sums of the values, with the dot products scaled by one over the square root of the key dimension.
source: "[[vaswani2017attention]]"
locator: "Section 3.2.1, Eq. (1)"
review: draft
---

Given a matrix of queries $Q \in \mathbb{R}^{n_{\text{query}} \times d_{\text{key}}}$, a matrix of keys $C \in \mathbb{R}^{n_{\text{key}} \times d_{\text{key}}}$ and a matrix of values $V \in \mathbb{R}^{n_{\text{key}} \times d_{\text{value}}}$, the **scaled dot-product attention** of the three is the $n_{\text{query}} \times d_{\text{value}}$ matrix

$$\mathrm{Attention}(Q, C, V) = \operatorname{softmax}\!\left(\frac{QC^\top}{\sqrt{d_{\text{key}}}}\right) V,$$

where the softmax is taken row by row, over the $n_{\text{key}}$ keys. Row $r$ of $QC^\top$ holds the $n_{\text{key}}$ dot products of the $r$-th query with every key; dividing by $\sqrt{d_{\text{key}}}$ and exponentiating turns them into a distribution over the $n_{\text{key}}$ values; the output of row $r$ is the weighted sum of the values under that distribution. The queries and keys of a multi-head attention layer are linear projections of the token vectors of a sequence, and in the original model they come from the same sequence: that is a self-attention layer.

> [!notation]
> - $Q$ — the matrix of queries: row $r$ is the query of token $r$, in $\mathbb{R}^{d_{\text{key}}}$.
> - $C$ — the matrix of keys: row $i$ is the key of token $i$, in $\mathbb{R}^{d_{\text{key}}}$. The source writes `K`.
> - $V$ — the matrix of values: row $i$ is the value of token $i$, in $\mathbb{R}^{d_{\text{value}}}$.
> - $d_{\text{key}}$ — the dimension of a query and of a key. The source writes `d_k`.
> - $d_{\text{value}}$ — the dimension of a value. The source writes `d_v`.
> - $r$ — the index of a query token, from $1$ to $n_{\text{query}}$.
> - $n_{\text{query}}$ — the number of query tokens.
> - $n_{\text{key}}$ — the number of key and value tokens: the length of the sequence in a self-attention layer.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $\mathrm{Attention}$ — the scaled dot-product attention of the three matrices: the map this note defines.

```quote
We call our particular attention "Scaled Dot-Product Attention" (Figure 2). The input consists of queries and keys of dimension $d_{k}$, and values of dimension $d_{v}$. We compute the dot products of the query with all keys, divide each by $\sqrt{d_{k}}$, and apply a softmax function to obtain the weights on the values. [...] We compute the matrix of outputs as: $$\mathrm{Attention}(Q,K,V)=\mathrm{softmax}(\frac{QK^{T}}{\sqrt{d_{k}}})V$$ (1)
```

```figure
id: attention-weighted-sum-of-values
title: Attention replaces the vector of a token by a weighted sum of the values of all tokens
about: A schematic of scaled dot-product attention for the query of one token, the last of five: its output is the sum of the values of all five tokens, each weighted by the softmax of the scaled dot product of its key with that query. The weights are made up for the picture, and the solid arrow carries the largest.
frame: 0 .. 12 | -0.9 .. 5.2
box: (0.4, 0.4) (2.0, 1.4) | the
box: (2.7, 0.4) (4.3, 1.4) | cat
box: (5.0, 0.4) (6.6, 1.4) | sat
box: (7.3, 0.4) (8.9, 1.4) | then
box: (9.6, 0.4) (11.2, 1.4) | it
arrow: (1.2, 1.4) (8.9, 3.6) | | grey dashed
arrow: (3.5, 1.4) (9.3, 3.6) | | second
arrow: (5.8, 1.4) (9.7, 3.6) | | grey dashed
arrow: (8.1, 1.4) (10.1, 3.6) | | grey dashed
arrow: (10.4, 1.4) (10.4, 3.6) | | grey dashed
box: (8.6, 3.6) (11.6, 4.8) | output at *it* | second
text: (3.6, 4.2) | the solid arrow: the largest weight
text: (6.0, -0.45) | each value weighted by how well its key matches the query of *it*
```

## Remarks

- The factor $1/\sqrt{d_{\text{key}}}$ is a variance fix. If the entries of a query and a key are independent with mean zero and variance one, their dot product has variance $d_{\text{key}}$; without the scaling, for large $d_{\text{key}}$ the dot products grow large and push the softmax into regions where it has extremely small gradients (the paper's footnote 1).
- The source names the two competing attention functions, additive and dot-product, and says the two are identical except for this factor; additive attention computes the compatibility with a one-hidden-layer feed-forward network.
- The definition is the layer of the [[Transformers|transformer]]; the softmax is what makes the weights a distribution over the tokens rather than an unnormalized sum, which is the one change the [[Linear attention model (definition)|linear attention model]] makes.
- A multi-head attention layer is built from this definition: its heads are scaled dot-product attention layers on their own projections.