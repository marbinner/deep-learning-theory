---
type: definition
kind: object
family: token-mixer
aliases: [Lightning Attention]
summary: "An I/O-aware tiled implementation of linear attention: the sequence is divided into blocks, and each block's output is the masked left product within the block plus the product of the block's queries with the state of all previous blocks."
axis: architecture
source: "[[qin2024various]]"
locator: "Section 3.2, Theorem 3.1 and Algorithm 3; the implementation MiniMax-01 uses is recalled in Section 2.2.1 of [[minimax2025minimax]]"
mechanism: linear-attention
cost-in-length: linear
state: fixed
variant-of: "[[Linear attention model (definition)]]"
review: draft
---

A **lightning attention** layer is a tiled, I/O-aware implementation of the [[Linear attention model (definition)|linear attention layer]] of a sequence of $N$ tokens with feature dimension $D$, which computes the same output as the linear attention layer but without the cumulative sum that the causal setting needs, at a time cost that grows linearly with the sequence length. The layer implements the linear attention of NormAttention, which the introducing paper says eschews the costly softmax and scaling operations of the conventional transformer ([[qin2024various]], Section 3.1), and writes the output of token $t$ as

$$\mathrm{out}_t^\top = \mathrm{qry}_t^\top \mathrm{KV}_t,$$

where $\mathrm{qry}_t$, $\mathrm{key}_t$ and $\mathrm{val}_t$ in $\mathbb{R}^{D}$ are the query, key and value of the token, and $\mathrm{KV}_t$ in $\mathbb{R}^{D \times D}$ is the state after $t$ tokens: the sum of the outer products $\mathrm{key}_s \mathrm{val}_s^\top$ of the keys and values of the tokens seen so far, as $s$ runs over the tokens seen.

The implementation divides the sequence into blocks of $n_{\text{block}}$ tokens. Within a block, the masked left product of the block's own queries, keys and values — the product $[(\mathrm{Qry}_t \mathrm{Key}_t^\top) \odot \mathrm{Mask}] \mathrm{Val}_t$ with no softmax — is computed in parallel; across blocks, the queries of a block are multiplied by the state that the previous blocks left, and the state is then updated with the block's own keys and values. The output of block $t$ is the sum of the two parts,

$$\mathrm{Out}_t = \bigl[(\mathrm{Qry}_t \mathrm{Key}_t^\top) \odot \mathrm{Mask}\bigr] \mathrm{Val}_t + \mathrm{Qry}_t\, \mathrm{KV},$$

and the state is updated by $\mathrm{KV} \leftarrow \mathrm{KV} + \mathrm{Key}_t^\top \mathrm{Val}_t$, where $\mathrm{Mask}$ is the $n_{\text{block}} \times n_{\text{block}}$ causal mask. The state has the fixed size $D \times D$ and does not grow with the sequence length (Algorithm 3 of [[qin2024various]]), and the time cost of the forward and the backward pass is of order $ND^2 + NbD$, linear in $N$ (Theorem 3.1 of [[qin2024various]]).

> [!notation]
> - $N$ — the length of the sequence: the number of tokens the layer acts on. The source writes `n`.
> - $D$ — the feature dimension of the queries, keys and values. The source writes `d`.
> - $n_{\text{block}}$ — the block size: the number of tokens in each block. The source writes `B`, and the wiki writes $B$ for the batch size, so the block size is written with a subscript here.
> - $\mathrm{qry}_t$, $\mathrm{key}_t$, $\mathrm{val}_t$ — the query, key and value of token $t$, vectors in $\mathbb{R}^{D}$.
> - $\mathrm{out}_t$ — the output of the layer for token $t$, a vector in $\mathbb{R}^{D}$.
> - $s$ — the index of a token seen so far, from $1$ to $t$.
> - $\mathrm{KV}_t$ — the state of the layer after $t$ tokens: the sum of the outer products $\mathrm{key}_s \mathrm{val}_s^\top$ of the keys and values of the tokens seen so far, a matrix in $\mathbb{R}^{D \times D}$.
> - $\mathrm{Qry}_t$, $\mathrm{Key}_t$, $\mathrm{Val}_t$, $\mathrm{Out}_t$ — the queries, keys, values and outputs of the tokens of block $t$, matrices in $\mathbb{R}^{n_{\text{block}} \times D}$.
> - $\mathrm{Mask}$ — the causal mask of a block: the $n_{\text{block}} \times n_{\text{block}}$ matrix with $\mathrm{Mask}_{ts} = 1$ if $t \geq s$ and $0$ otherwise.

```quote
We use a tiling technique to compute linear attention in a causal setting. [...] The complete algorithm is detailed in Algorithm 2. This algorithm has a time complexity of $O(nd^{2})$, but it is not GPU-friendly, making it slower than the first approach. [...] By using the above strategy to divide the matrix into multiple blocks, we obtain the Lightning Attention Forward Pass. [...] The time complexity of Lightning Attention is $O(nd^{2}+nBd)$11
1

we choose $B\approx d$ in practice, the time complexity is $O(nd^{2})$.. [...] The intra- and inter-block operations are segregated, with intra-blocks employing the left product and inter-blocks utilizing the right product.
```

## Remarks

- **What it changes and what it keeps.** Lightning attention changes the [[Linear attention model (definition)|linear attention layer]] in one place: it computes the causal linear attention by tiling, so that no cumulative sum over the causal mask is ever needed, and the cost becomes of order $ND^2 + NbD$ instead of the $O(N^2 D)$ of the masked left product or the slow, not-GPU-friendly recurrence of the right product alone ([[qin2024various]], Section 3.1). It keeps the layer itself: the output is the query read from the state of outer products, and the state has the fixed size $D \times D$ ([[qin2024various]], Sections 3.1 to 3.4).
- **The state.** The state $\mathrm{KV}$ is the transpose of the matrix $M$ of the [[Linear attention model (definition)|linear attention layer]]: the sum of the outer products $\mathrm{key}_s \mathrm{val}_s^\top$ that the tokens write into it, kept in $\mathbb{R}^{D \times D}$; the layer's output is the query read from $\mathrm{KV}^\top$ ([[qin2024various]], Eq. 4: `\mathbf{o}_t^\top = \mathbf{q}_t^\top \mathbf{kv}_t`). It does not grow with the sequence length, which is why the entry's `state` is `fixed`; [[minimax2025minimax]] reports a limited retrieval ability for pure linear attention and motivates the hybrid pattern by it, without attributing the weakness to the size of the state.
- **The two sources.** [[qin2024various]] introduces the mechanism and proves its complexity; [[minimax2025minimax]] is the deployment: MiniMax-01 uses lightning attention in seven of every eight of its layers and one softmax attention layer in the eighth, because the report observes that lightning attention has limited retrieval ability ([[minimax2025minimax]], Sections 2 and 2.2.2). The released configuration of MiniMax-Text-01 lists the pattern in its `attn_type_list` (the configuration file of the released weights, not the report).
- **Symbols.** The source writes the sequence length `n`, the feature dimension `d` and the state `\mathbf{kv}`; this note writes them $N$, $D$ and $\mathrm{KV}$, because $n$ and $d$ are the wiki's number of training examples and input dimension. The source's block size `B` is written $n_{\text{block}}$ here, because the wiki reserves $B$ for the batch size, and its `\mathbf{q}`, `\mathbf{k}`, `\mathbf{v}` and `\mathbf{o}` are written with upright names, because the wiki reserves $q$, $k$, $v$ and $o$. The source's display formula in the quote above keeps its own notation.
- **What the definition does not say.** The entry says what the layer computes, not what a trained layer does. The introducing paper measures the training speed on its own models and hardware, and the complexity bound counts the arithmetic of one layer with the block size $n_{\text{block}}$ fixed; the paper chooses $B \approx d$ in practice ([[qin2024various]], Theorem 3.1 footnote).