---
type: definition
kind: object
family: token-mixer
aliases: [Linear attention, Linear self-attention]
summary: A self-attention layer with the softmax removed, so that the weight it puts on each token is the inner product of its key with the query and the layer output is an unnormalized sum of the value vectors.
axis: architecture
source: "[[vonoswald2023transformers]]"
locator: "Section 2"
review: draft
---

A **linear attention layer** acts on a sequence of tokens $e_1, \dots, e_n$. Each token is mapped to a key, a query and a value by linear maps, and the layer adds to token $j$ the unnormalized sum of the value vectors,

$$\Delta e_j = \sum_{i=1}^{n} v_i \, c_i^\top q_j ,$$

in place of the softmax-weighted sum $\sum_{i=1}^{n} v_i \, \operatorname{softmax}(c_1^\top q_j, \dots, c_n^\top q_j)$ of a standard [[Transformers|transformer]] self-attention layer. Because there is no softmax, the layer output is linear in the keys and the queries: it equals the matrix

$$M = \sum_{i=1}^{n} v_i c_i^\top$$

applied to the query, and $M$ is a sum of outer products of values and keys that the tokens write into it and the query reads from it.

> [!notation]
> - $e_j$ — token $j$ of the sequence that the attention layer acts on: the pair of an input and its label.
> - $c_i$ — the key of token $i$: its token vector mapped by a linear map.
> - $q_j$ — the query of token $j$: its token vector mapped by a linear map.
> - $v_i$ — the value of token $i$: its token vector mapped by a linear map.
> - $M$ — the matrix of a linear attention layer: the sum of the outer products $v_i c_i^\top$ that the tokens write, applied to the query.
> - $\Delta$ — a change of the token values in one layer update, as in $\Delta e_j$.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.

```quote
with $P_{h},V_{h},K_{h}$ the projection, value and key matrices, respectively, and $q_{h,i}$ the query, all for the $h$-th head. [...] $V_{h}=[v_{h,1},\dots,v_{h,N}]$ and key $K_{h}=[k_{h,1},\dots,k_{h,N}]$ matrices consist of vectors $v_{h,i}=W_{h,V}e_{i}$ and $k_{h,i}=W_{h,K}e_{i}$; likewise, the query is produced by linearly projecting the tokens, $q_{h,j}=W_{h,Q}e_{j}$. [...] The self-attention layer described above corresponds to the one used in the standard Transformer model. Following Schlag et al. (2021), we now introduce our first (and only) departure from the standard model, and omit the softmax operation in equation 1, leading to the linear self-attention (LSA) layer $e_{j}\leftarrow e_{j}+\text{LSA}_{\theta}(j,\{e_{1},\ldots,e_{N}\})=e_{j}+\sum_{h}P_{h}V_{h}K_{h}^{T}q_{h,j}$
```

## Remarks

- The source defines the layer by omitting the softmax from the standard self-attention update, Eq. (1) of [[vonoswald2023transformers]], following [[schlag2021linear]]. In their notation the query of token $j$ is `W_Q e_j` and the key and value of token $i$ are `W_K e_i` and `W_V e_i`, with `W_K`, `W_Q`, `W_V` and the projection `P` the trainable matrices of the layer, summed over the heads; the source writes `N` for the number of tokens. Bias terms are omitted.
- [[schlag2021linear]] call the same layer "self-attention without softmax" and show that its update is the additive outer-product update rule of a fast weight programmer: $M$ is the fast-weight matrix, written by outer products $v_i c_i^\top$ as tokens arrive and read by the matrix-vector product with the query.
- The definition says what the layer computes, not what a trained layer does. In the experiments of [[vonoswald2023transformers]] the tokens are pairs $e_j = (x_j, y_j)$ of an input and its label; see [[A linear self-attention layer implements one step of gradient descent]] for what one layer can be given weights to do on such tokens.
- The layer is a departure from the standard transformer in one place and only: the softmax is gone. Softmax linearization variants keep a positive feature map and a normalizing denominator, and so compute a weighted average rather than the unnormalized sum above ([[schlag2021linear]], Section 3.2).