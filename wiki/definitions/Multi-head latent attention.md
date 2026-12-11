---
type: definition
kind: object
family: token-mixer
aliases: [MLA]
summary: "Attention whose keys and values of every head are compressed into one low-rank latent vector, which, together with one shared positional key, is the only key-value quantity cached during generation, of DeepSeek-V2."
axis: architecture
source: "[[deepseek2024deepseek]]"
locator: "Section 2.1, Equations 9–19"
mechanism: softmax-attention
cost-in-length: quadratic
state: growing
key-value-sharing: latent
review: draft
---

A **multi-head latent attention** (MLA) layer is the attention layer of [[DeepSeek-V2]]: the keys and values of every head are compressed into one low-rank latent vector, and during generation the only key-value quantities cached are that latent vector and the one shared positional key. On a sequence of $N$ token vectors, collected in the $N \times d_{\text{model}}$ matrix $Z$, the keys and values are compressed into the key-value latent and the queries into the query latent,

$$\mathrm{KV} = Z M^{\mathrm{dkv}}, \qquad \mathrm{Q} = Z M^{\mathrm{dq}},$$

where $M^{\mathrm{dkv}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{c}}}$ and $M^{\mathrm{dq}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{q}}}$ are learned down-projections, and $d_{\text{c}}, d_{\text{q}} \ll h d_{\text{head}}$ are the key-value and query compression dimensions. Head $i$ reads its compressed key, value and query from the latents by the slices of the learned up-projections $M^{\mathrm{uk}}$, $M^{\mathrm{uv}}$ and $M^{\mathrm{uq}}$ belonging to that head, written $\mathrm{k}_{t,i}^{\mathrm{C}}$, $\mathrm{v}_{t,i}^{\mathrm{C}}$ and $\mathrm{q}_{t,i}^{\mathrm{C}}$ for the compressed key, value and query of head $i$ at token $t$. Because the [[RoPE|rotary position embedding]] of a key cannot be absorbed into the query projection, a second pair of projections carries it on separate vectors: the positional queries $\mathrm{r}_{t,1}, \dots, \mathrm{r}_{t,h}$ are the rotary position embedding of the query latent projected by $M^{\mathrm{qr}}$, and the one shared positional key is $\mathrm{s}_t = \mathrm{RoPE}(Z_t M^{\mathrm{kr}})$, where $Z_t$ is the token vector of token $t$ and $d_{\text{rope}}$ is the per-head dimension of the decoupled queries and key. The head's query and key are the concatenations

$$\mathrm{q}_{t,i} = [\mathrm{q}_{t,i}^{\mathrm{C}}; \mathrm{r}_{t,i}], \qquad \mathrm{k}_{t,j} = [\mathrm{k}_{t,j}^{\mathrm{C}}; \mathrm{s}_t]$$

of dimensions $d_{\text{head}} + d_{\text{rope}}$, and the layer output is

$$\mathrm{o}_{t,i} = \sum_{j=1}^{t} \operatorname{softmax}_j\!\left(\frac{\mathrm{q}_{t,i}^\top \mathrm{k}_{j,i}}{\sqrt{d_{\text{head}} + d_{\text{rope}}}}\right) \mathrm{v}_{j,i}, \qquad \mathrm{u}_t = \mathrm{Concat}(\mathrm{o}_{t,1}, \dots, \mathrm{o}_{t,h})\, M^{\mathrm{o}},$$

which is the [[Scaled dot-product attention|scaled dot-product attention]] of the heads on their compressed and positional parts, concatenated and projected once more by $M^{\mathrm{o}} \in \mathbb{R}^{h d_{\text{head}} \times d_{\text{model}}}$, as the heads of a [[Multi-head attention]] layer are. During inference only the key-value latent and the shared positional key are cached, $d_{\text{c}} + d_{\text{rope}}$ elements per token and layer, and the up-projections $M^{\mathrm{uk}}$ and $M^{\mathrm{uv}}$ can be absorbed into the query and output projections, so the keys and values are never computed out for attention.

> [!notation]
> - $Z$ — the input: the $N \times d_{\text{model}}$ matrix whose rows are the token vectors.
> - $N$ — the number of tokens in the input sequence.
> - $\mathrm{KV}$ — the matrix of key-value latent vectors: its row for token $t$ is the key-value latent of that token, in $\mathbb{R}^{d_{\text{c}}}$. The source writes `$\mathbf{c}_{t}^{KV}$` for the row.
> - $\mathrm{Q}$ — the matrix of query latent vectors: its row for token $t$ is the query latent of that token, in $\mathbb{R}^{d_{\text{q}}}$. The source writes `$\mathbf{c}_{t}^{Q}$` for the row.
> - $M$ — the learned projections of the layer, with the source's superscripts: $M^{\mathrm{dkv}}$ and $M^{\mathrm{dq}}$ down-project the input into the latents, $M^{\mathrm{uk}}$, $M^{\mathrm{uv}}$ and $M^{\mathrm{uq}}$ up-project the latents into the compressed keys, values and queries, $M^{\mathrm{kr}}$ and $M^{\mathrm{qr}}$ produce the shared positional key and the positional queries, and $M^{\mathrm{o}}$ projects the concatenated head outputs. The source writes `W^DKV`, `W^DQ`, `W^UK`, `W^UV`, `W^UQ`, `W^KR`, `W^QR` and `W^O`.
> - $d_{\text{c}}$ — the key-value compression dimension. The source writes `d_c`.
> - $d_{\text{q}}$ — the query compression dimension. The source writes `d_c'`.
> - $d_{\text{head}}$ — the dimension of one attention head. The source writes `d_h`.
> - $d_{\text{rope}}$ — the per-head dimension of the decoupled queries and key, the rotary part of a head's query and key. The source writes `d_h^R`.
> - $\mathrm{k}_{t,i}$, $\mathrm{v}_{t,i}$, $\mathrm{q}_{t,i}$ — the key, value and query of head $i$ at token $t$: with the positional parts appended, the key and query of the head; the value is the compressed value $\mathrm{v}_{t,i}^{\mathrm{C}}$. The source writes `$\mathbf{k}_{t,i}$`, `$\mathbf{v}_{t,i}^{C}$` and `$\mathbf{q}_{t,i}$`.
> - $\mathrm{r}_{t,i}$ — the positional query of head $i$ at token $t$, in $\mathbb{R}^{d_{\text{rope}}}$. The source writes `$\mathbf{q}_{t,i}^{R}$`.
> - $\mathrm{s}_t$ — the one shared positional key, in $\mathbb{R}^{d_{\text{rope}}}$. The source writes `$\mathbf{k}_{t}^{R}$`.
> - $\mathrm{o}_{t,i}$, $\mathrm{u}_t$ — the output of head $i$ at token $t$, and the output of the layer. The source writes `$\mathbf{o}_{t,i}$` and `$\mathbf{u}_{t}$`.

```quote
The core of MLA is the low-rank joint compression for keys and values to reduce KV cache: [...] where $\mathbf{c}_{t}^{KV}\in\mathbb{R}^{d_{c}}$ is the compressed latent vector for keys and values; $d_{c}(\ll d_{h}n_{h})$ denotes the KV compression dimension; [...] During inference, MLA only needs to cache $\mathbf{c}_{t}^{KV}$, so its KV cache has only $d_{c}l$ elements, where $l$ denotes the number of layers. In addition, during inference, since $W^{UK}$ can be absorbed into $W^{Q}$, and $W^{UV}$ can be absorbed into $W^{O}$, we even do not need to compute keys and values out for attention. [...] As a solution, we propose the decoupled RoPE strategy that uses additional multi-head queries $\mathbf{q}_{t,i}^{R}\in\mathbb{R}^{d_{h}^{R}}$ and a shared key $\mathbf{k}_{t}^{R}\in\mathbb{R}^{d_{h}^{R}}$ to carry RoPE, where $d_{h}^{R}$ denotes the per-head dimension of the decoupled queries and key. [...] During inference, the decoupled key should also be cached. Therefore, DeepSeek-V2 requires a total KV cache containing $(d_{c}+d_{h}^{R})l$ elements.
```

## Remarks

- The core of MLA is the low-rank joint compression for keys and values, to reduce the key-value cache: each head is the [[Scaled dot-product attention|scaled dot-product attention]] of [[Multi-head attention]] on projections of the latents, and the layer caches, per token and layer, one key-value latent and one shared positional key, $(d_{\text{c}} + d_{\text{rope}})$ elements in total (Section 2.1.2). The [[DeepSeek Sparse Attention]] note instantiates this layer under its lightning indexer; the DeepSeek-V3.2 paper instantiates its sparse attention under MLA in the MQA mode of MLA, where each latent vector, the key-value entry of MLA, is shared across all query heads of the query token (`deepseek2025pushing`, Section 2.1).
- The paper reports that MLA requires the key-value cache of grouped-query attention with only 2.25 groups while performing better than multi-head attention, and that in ablations it needs 14% (small mixture-of-experts models) and 4% (large ones) of the key-value cache of multi-head attention (Table 1, Section 2.1.4, Appendix D.2).
- The query compression is not part of the cache saving: it reduces the activation memory during training (Section 2.1.2). The decoupled rotary strategy exists because applying the rotary position embedding to the compressed keys would couple the key up-projection with a position-sensitive matrix and break its absorption into the query projection (Section 2.1.3).
- In DeepSeek-V2 the numbers are $h = 128$, $d_{\text{head}} = 128$, $d_{\text{c}} = 512$, $d_{\text{q}} = 1536$ and $d_{\text{rope}} = 64$ (Section 3.1.2), and the same layer is used in every one of its 60 layers. The released configuration file of deepseek-ai/DeepSeek-V2 (an external artefact, not part of the paper) carries the same numbers under the field names `kv_lora_rank` 512, `q_lora_rank` 1536, `qk_nope_head_dim` 128, `qk_rope_head_dim` 64 and `v_head_dim` 128.
- The source writes the token vectors and the projections in bold, `$\mathbf{h}_{t}$`, `$\mathbf{c}_{t}^{KV}$`, `$\mathbf{q}_{t,i}^{R}$` and `$\mathbf{W}^{UK}$`, and uses `n_h` for the number of heads, `d_h` for the per-head dimension and `l` for the number of layers; this note uses $Z$, $N$, $\mathrm{KV}$, $\mathrm{Q}$, $M$, $h$, $d_{\text{head}}$ and $d_{\text{rope}}$, because `$h$`, `$d$`, `$W$`, `$P$`, `$k$`, `$o$`, `$t$`, `$q$`, `$c$`, `$u$`, `$r$` and `$s$` carry other meanings on the pages this note builds on, and `$l$` is the layer index. The input symbols `$Z$` and `$N$` follow [[Differential attention]].