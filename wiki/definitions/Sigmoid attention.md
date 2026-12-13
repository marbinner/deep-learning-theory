---
type: definition
kind: object
family: token-mixer
aliases: [Sigmoid self-attention]
summary: "Attention whose weights are an element-wise sigmoid of the scaled query-key dot products plus a bias, instead of a row-wise softmax."
axis: architecture
source: "[[ramapuram2025theory]]"
locator: "Section 2, Eq. (3), and Appendix E"
variant-of: "[[Multi-head attention]]"
mechanism:
cost-in-length: quadratic
state: growing
key-value-sharing: none
review: draft
---

A **sigmoid attention** layer is a [[scaled dot-product attention]] layer whose row-wise softmax is replaced, entry by entry, by a logistic sigmoid of the scaled dot products plus a scalar bias:

$$\mathrm{SigmoidAttn}(Q, C, V) = \operatorname{sigmoid}\!\left(\frac{QC^\top}{\sqrt{d_{\text{key}}}} + \beta\right) V .$$

The sigmoid acts on each of the $n_{\text{query}} \times n_{\text{key}}$ logits on its own, so the weights of a row are computed independently of one another and need not sum to one; the output of a row is the sum of the values weighted by those numbers. The source adds the same bias $\beta$ to every logit and, for its self-attention layers, sets $\beta = -\log n_{\text{key}}$ by default, the order-optimal choice that keeps the sum of a row of weights near one as the sequence grows (Appendix E). A multi-head layer combines $h$ such layers with an output projection, as in [[multi-head attention]].

> [!notation]
> - $Q$ — the matrix of queries: row $r$ is the query of token $r$, in $\mathbb{R}^{d_{\text{key}}}$.
> - $C$ — the matrix of keys: row $j$ is the key of token $j$, in $\mathbb{R}^{d_{\text{key}}}$. The source writes `K`.
> - $V$ — the matrix of values: row $j$ is the value of token $j$, in $\mathbb{R}^{d_{\text{value}}}$.
> - $d_{\text{key}}$ — the dimension of a query and of a key. The source writes `d_{qk}`.
> - $d_{\text{value}}$ — the dimension of a value.
> - $n_{\text{query}}$ — the number of query tokens.
> - $n_{\text{key}}$ — the number of keys, which for a self-attention layer is the length of the sequence. The source writes `n`.
> - $\beta$ — the scalar added to every attention logit before the sigmoid. The source writes `b`.
> - $h$ — the number of heads of a multi-head layer.
> - $\operatorname{sigmoid}$ — the logistic sigmoid, applied entry by entry.
> - $\mathrm{SigmoidAttn}$ — the sigmoid attention of the three matrices: the map this note defines.

```quote
Attention is a key part of the transformer architecture. It is a sequence-to-sequence mapping that transforms each sequence element into a weighted sum of values. The weights are typically obtained as the softmax of dot products between keys and queries. [...] In this work, we relax this constraint by substituting the row-wise softmax operation with an element-wise sigmoid nonlinearity.
```

## Remarks

- The source writes `K` for the matrix of keys, `d_{qk}` for the dimension of a query and a key, `n` for the sequence length and `^T` for the transpose; this note writes $C$, $d_{\text{key}}$, $n_{\text{key}}$ and $^\top$. It writes `σ` for the logistic sigmoid, which this note writes $\operatorname{sigmoid}$ because $\sigma$ is a standard deviation in the wiki's notation.
- With the bias, the output of a row has a finite limit as the number of tokens grows: the sum over the tokens, read against their empirical measure, tends to an integral over the measure that the tokens are drawn from (Eq. (4)).
- The source's reason for removing the softmax is that it can concentrate the attention on a few features and that its row-wise reduction slows the efficient attention kernels (Section 1). The weights of a sigmoid attention layer are not a distribution over the tokens.
