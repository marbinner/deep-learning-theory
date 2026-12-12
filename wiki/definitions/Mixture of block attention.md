---
type: definition
kind: object
family: token-mixer
aliases: [MoBA]
summary: "Mixture of Block Attention: a block-sparse attention of Moonshot AI in which a top-k gate over mean-pooled keys selects the blocks each query attends to."
axis: architecture
uses: ["[[Scaled dot-product attention]]"]
source: "[[lu2025moba]]"
locator: "Section 2.2, Eqs. (2)-(6)"
mechanism: softmax-attention
cost-in-length: other
state: growing
key-value-sharing: none
review: draft
---

A **mixture of block attention** (MoBA) layer is a [[Multi-head attention]] layer in which each query token attends only to the tokens of the blocks of keys that a gate selects: the context of length $n_{\text{key}}$ is divided into blocks of size $n_{\text{block}}$, the affinity of a query for a block is the inner product of the query with the mean-pooled keys of that block, and a top-$k$ gate keeps the $k$ highest-scoring blocks. For a query token $q$, as in [[Scaled dot-product attention]], with keys $C$ and values $V$ as in that definition, the layer computes

$$\mathrm{MoBA}(q, C, V) = \operatorname{softmax}\!\left(q\, C[\mathcal{I}]^{\top}\right) V[\mathcal{I}],$$

where $\mathcal{I} \subseteq [n_{\text{key}}]$ is the set of selected keys and values, the union of the ranges of the blocks the gate keeps, and $C[\mathcal{I}]$, $V[\mathcal{I}]$ are the keys and the values of the tokens in $\mathcal{I}$. The $i$-th block is the range

$$\mathcal{I}_i = [(i-1)\, n_{\text{block}} + 1,\; i\, n_{\text{block}}],$$

and the gate keeps a block $i$ when its score $s_i$ is among the $k$ largest of the $n_{\text{blocks}}$ scores, and drops it otherwise:

$$g_i = \begin{cases} 1 & s_i \in \operatorname{Topk}\bigl(\{s_j \mid 1 \le j \le n_{\text{blocks}}\},\, k\bigr), \\ 0, & \text{otherwise}, \end{cases} \qquad s_i = \bigl\langle q,\; \mathrm{pool}(C[\mathcal{I}_i]) \bigr\rangle,$$

where $\mathrm{pool}(C[\mathcal{I}_i])$ is the mean of the keys of block $i$ along the sequence dimension. The source states that the context length is divisible by the number of blocks; $n_{\text{blocks}} = n_{\text{key}} / n_{\text{block}}$ counts the blocks. Causality is kept in two ways: no query is routed to a block that lies entirely after its own position — its score is set to $-\infty$ and its gate to $0$ — and every token is routed to its own current block, the block that contains it, with a causal mask inside that block, because the mean pooling over the whole current block would otherwise carry information from tokens that come after it. The gate has no parameters of its own: the scores are inner products of the queries with the pooled keys, and the layer adds no parameters to the attention it replaces.

> [!notation]
> - $q$ — the query of one token, a vector in $\mathbb{R}^{d_{\text{key}}}$, as in [[Scaled dot-product attention]].
> - $\mathcal{I}$ — the set of positions of the selected keys and values: the union of the ranges of the blocks the gate keeps; $\mathcal{I}_i$ is the range of the $i$-th block, $(i-1)\, n_{\text{block}} + 1$ through $i\, n_{\text{block}}$. The source writes `I` and `I_{i}`.
> - $n_{\text{block}}$ — the block size: the number of tokens in one block. The source writes `B`; the wiki writes $B$ for the batch size, so the block size is written with a subscript here.
> - $n_{\text{blocks}}$ — the number of blocks: the context length $n_{\text{key}}$ divided by $n_{\text{block}}$. The source writes `n`; this note writes $n_{\text{blocks}}$ because `n` is the number of training examples in the wiki.
> - $g_i$ — the gate value of block $i$: $1$ when the block is kept, $0$ when it is dropped.
> - $s_i$ — the affinity score of block $i$ for the query: the inner product of the query with the mean of the keys of the block.
> - $\mathrm{pool}$ — the mean of the rows of a matrix of keys along the sequence dimension: one pooled key per block. The source writes `mean\_pool`.
> - $\operatorname{Topk}$ — the set of the $k$ largest scores of its argument.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $\mathrm{MoBA}$ — the mixture of block attention of the query, the keys and the values: the map this note defines.

```quote
Different from standard attention where each query tokens attend to the entire context, MoBA enables each query token to only attend to a subset of keys and values: $$\mathrm{MoBA}({\bm{q}},{\bm{K}},{\bm{V}})=\mathrm{Softmax}{\left({\bm{q}}{{\bm{K}}[I]}^{\top}\right)}{\bm{V}}[I],$$ (2) where $I\subseteq[N]$ is the set of selected keys and values. [...] We further denote $B=\frac{N}{n}$ to be the block size and $$I_{i}=\left[(i-1)\times B+1,i\times B\right]$$ (3) to be the range of the $i$-th block. [...] where $\mathrm{Topk}(\cdot,k)$ denotes the set containing $k$ highest scores among the affinity scores calculated for each block. In this work, the score $s_{i}$ is computed by the inner product between ${\bm{q}}$ and the mean pooling of ${\bm{K}}[I_{i}]$ along the sequence dimension: $$s_{i}=\langle{\bm{q}},\mathrm{mean\_pool}({\bm{K}}[I_{i}])\rangle$$ (6)
```

## Remarks

- **The layer of the source.** The source describes the layer for a single query and a single head, and says the extension to multi-head attention is the concatenation of the outputs of the single-head operations (Section 2.1); this note keeps that structure and links [[Multi-head attention]] for the heads and projections.
- **The gate is parameter-free.** The scores are inner products of the query with the pooled keys; no matrix of parameters enters the gate, and the source says MoBA "does not introduce new parameters or remove existing ones" against full attention (Section 3.1).
- **Causality.** No query is routed to a future block, and every token is routed to its own current block with a causal mask inside it, since mean pooling across the whole current block would include information from future tokens (Section 2.2). The source reads the enforced current-block attention as the role of shared experts in mixture-of-experts architectures.
- **Special cases.** [[Sliding-window attention]] and [[Attention sinks]] are two special cases of the layer, with a gate that always keeps the most recent blocks and one that always keeps the first and the recent blocks, so the layer can approximate many static sparse attention patterns (Section 2.2). The top-$k$ gate is the top-$k$ gating mechanism of mixture of experts, as the source says; it is not the router of a feed-forward mixture of experts, which is why `variant-of` is left empty and the entry names [[Multi-head attention]] in its text.
- **Implementation.** The source's implementation groups the query tokens by their assigned blocks, computes the attention of each block with a variable-length [[FlashAttention]], computes the current block and the historical blocks separately, and combines the two outputs by online softmax (Section 2.3, Algorithm 1).
- **Cost in length.** The source reports that the layer is more efficient than full attention, implemented with FlashAttention, across all the context lengths it tests, and that its advantage over standard FlashAttention grows as the sequences grow longer, the two performing comparably at smaller scales, and calls the complexity sub-quadratic (Section 3.4, Figure 2), without a complexity class, so this note records `other` for the catalogue property, as [[Native sparse attention]] does for its own. With the block size $n_{\text{block}}$ and the number of kept blocks $k$ fixed, the layer scores every block — $n_{\text{blocks}}$ scores per query — before the top-$k$ choice, which grows with $n_{\text{key}}$; the source does not resolve what this makes the total cost.
- **In the source's notation.** The source writes the query, keys and values in bold, `${\bm{q}}$`, `${\bm{K}}$`, `${\bm{V}}$`; the context length `N`, the number of blocks `n` and the block size `B`; this note writes $n_{\text{key}}$ for the context length because $n$ is the number of training examples in the wiki, $n_{\text{blocks}}$ for the number of blocks, and $n_{\text{block}}$ for the block size because `B` is the batch size in the wiki, as in [[Lightning attention]]. It writes the gate `g_{i}` and the score `s_{i}`, which keep their letters here. Its `mean\_pool` is written $\mathrm{pool}$ and its `Topk` is written $\operatorname{Topk}$, as in [[Auxiliary-loss-free load balancing]].
- **What the definition does not say.** The block size $n_{\text{block}}$ and the number of kept blocks $k$ are hyperparameters of the layer that the source sets per experiment — 512 and 3 in its scaling-law runs at a context of 8K, 4096 and 12 in its 1M-token continual pre-training (Sections 3.1, 3.3) — and the definition fixes neither. The definition is of the layer, not of what a trained layer does with its selection; the source reports the scaling laws, the hybrid training recipes and the efficiency of the layer in models it trains (Sections 3.1–3.4).