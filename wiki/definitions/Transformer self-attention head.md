---
type: definition
kind: object
summary: A single-head self-attention layer followed by an elementwise activation, with the query-key product collapsed to one matrix and the output read at one token position.
axis: architecture
source: "[[edelman2022inductive]]"
locator: "Section 4.2"
review: draft
---

Fix an input length $T$, a query position $\tau\in[T]$, a hidden dimension $m$, and token embeddings $\xi_1,\dots,\xi_T\in\mathbb{R}^d$. Let $P\in\mathbb{R}^{d\times m}$ be a value matrix and $M\in\mathbb{R}^{d\times d}$ a combined query-key matrix, and let

$$\alpha_t:=\operatorname{softmax}\!\left(\xi_\tau^\top M\xi_1,\dots,\xi_\tau^\top M\xi_T\right)_t$$

be the attention weight on token $t$. A **transformer self-attention head** is the map

$$f_{\mathrm{head}}(\xi_1,\dots,\xi_T;P,M):=\varphi\!\left(P^\top\sum_{t\in[T]}\alpha_t \xi_t\right),$$

where the activation $\varphi$ is applied entrywise to the vector in $\mathbb{R}^m$. The query-token attention is the softmax of the scaled-dot-product scores of [[Scaled dot-product attention]] with the query of token $\tau$ and one head whose query and key projections are combined in $M$.

```quote
$\displaystyle f_{\mathsf{tf{\text{-}}head}}(X;W_{V},W_{QK}):=\sigma\left(W_{V}^{\top}X^{\top}\mathsf{softmax}\left(XW_{QK}^{\top}x_{\tau}\right)\right)$

which is obtained from the general formulation by setting the context to be $x_{\tau}$, $\mathsf{Score}(X,x_{\tau};W_{QK})=XW_{QK}^{\top}x_{\tau}$, $\mathsf{Norm}=\mathsf{softmax}$ and $\phi_{\mathrm{out}}=\sigma$.
```

> [!notation]
> - $T$ — the number of tokens in one input sequence.
> - $\tau$ — the position of the query token whose embedding the attention reads, in $[T]$.
> - $\xi_t$ — the embedding of token $t$, a vector in $\mathbb{R}^d$; the source writes it `x_t`.
> - $P$ — the value matrix of the head, in $\mathbb{R}^{d\times m}$; the source writes it `W_V`.
> - $M$ — the combined query-key matrix of the head, in $\mathbb{R}^{d\times d}$; the source writes it `W_QK`.
> - $\alpha_t$ — the attention weight that the head puts on token $t$.
> - $f_{\mathrm{head}}$ — the transformer self-attention head: the map this note defines.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.

## Remarks

- The source writes the activation as `\sigma`, the matrices as `W_V` and `W_QK`, the sequence as `X` and the query token as `x_\tau`. This note writes $\varphi$, $P$, $M$, and the token sequence $\xi_1,\dots,\xi_T$, because in this wiki $X$ is the matrix of training inputs and $W$ is the weight matrix of a layer.
- The source sets the hidden dimension to $d$ and removes the output linear layer $W_C$ for the analysis of a single head (Section 4.2); the definition keeps a general output dimension $m$, as the general Transformer head of its Definition 3.2 has. The single-head class of the source is the case $m=d$ with $M$ standing for $W_QW_K^\top$.
- The source takes the query position $\tau$ fixed throughout Section 4.2. The function class does not include the query embedding $\xi_\tau$ as a separate argument: it is one of the $T$ token embeddings.
