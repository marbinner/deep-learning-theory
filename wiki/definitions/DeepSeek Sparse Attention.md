---
type: definition
kind: object
family: token-mixer
aliases: [DSA]
summary: "The attention of DeepSeek-V3.2, which keeps the key-value entries of the tokens with the largest indexer score for each query and attends over those entries alone."
axis: architecture
source: "[[deepseek2025pushing]]"
locator: "Section 2.1"
mechanism: softmax-attention
cost-in-length: quadratic
state: growing
key-value-sharing: latent
variant-of: "[[Multi-head latent attention]]"
review: draft
---

**DeepSeek sparse attention** (DSA) is the attention layer of [[DeepSeek-V3.2]]: for each query token it keeps only the $k$ preceding key-value entries with the largest index score and applies [[Scaled dot-product attention|softmax attention]] over those entries alone. A **lightning indexer** with $J$ heads computes the index score of a query token with token vector $h$ against a preceding token with token vector $h'$ as

$$a(h, h') = \sum_{j=1}^{J} \beta_j(h) \operatorname{ReLU}\left( q_j(h)^\top g(h') \right),$$

where the indexer query $q_j(h)$ and the weight $\beta_j(h)$ are computed from the query token vector $h$ and the indexer key $g(h')$ from the preceding token vector $h'$. Writing $\mathcal{S}(h)$ for the set of the $k$ preceding tokens with the largest $a(h, h')$, the layer output for the query token is

$$u(h) = \mathrm{Attn}\left( h, \left\{ c(h') \right\}_{h' \in \mathcal{S}(h)} \right),$$

where $c(h')$ is the key-value entry of a preceding token and $\mathrm{Attn}$ is the attention over the selected entries. In DeepSeek-V3.2 the entries are the latent vectors of [[Multi-head latent attention]] in its multi-query mode, so that each latent vector is shared across all query heads of the query token.

> [!notation]
> - $h$ — the token vector of a query token; $h'$ is that of a preceding token.
> - $J$ — the number of heads of the lightning indexer.
> - $a(h, h')$ — the index score of a query token against a preceding token.
> - $q_j(h)$ — the indexer query of head $j$ for the query token.
> - $g(h')$ — the indexer key of a preceding token.
> - $\beta_j(h)$ — the weight that the indexer puts on head $j$ for the query token.
> - $c(h')$ — the key-value entry of a preceding token: the latent vector of multi-head latent attention.
> - $\mathcal{S}(h)$ — the set of the $k$ preceding tokens that the query token selects.
> - $u(h)$ — the attention output for the query token.
> - $\mathrm{Attn}$ — the attention over a set of key-value entries: the softmax attention of multi-head latent attention.
> - $\operatorname{ReLU}$ — the rectifier, $\max(0, \cdot)$.
> - $T$ — the length of the sequence; the source writes `L`.

```quote
The prototype of DSA primarily consists of two components: a lightning indexer and a fine-grained token selection mechanism. [...] The lightning indexer computes the index score $I_{t,s}$ between the query token $\mathbf{h}_{t}\in\mathbb{R}^{d}$ and a preceding token $\mathbf{h}_{s}\in\mathbb{R}^{d}$, determining which tokens to be selected by the query token: [...] where $H^{I}$ denotes the number of indexer heads; $\mathbf{q}^{I}_{t,j}\in\mathbb{R}^{d^{I}}$ and $w_{t,j}^{I}\in\mathbb{R}$ are derived from the query token $\mathbf{h}_{t}$; and $\mathbf{k}^{I}_{s}\in\mathbb{R}^{d^{I}}$ is derived from the preceding token $\mathbf{h}_{s}$. We choose ReLU as the activation function for throughput consideration. [...] Given the index scores $\{I_{t,s}\}$ for each query token $\mathbf{h}_{t}$, our fine-grained token selection mechanism retrieves only the key-value entries $\{\mathbf{c}_{s}\}$ corresponding to the top-k index scores. Then, the attention output $\mathbf{u}_{t}$ is computed by applying the attention mechanism between the query token $\mathbf{h}_{t}$ and the sparsely selected key-value entries $\{\mathbf{c}_{s}\}$: [...]
```

## Remarks

- **Instantiation.** The paper instantiates DSA under multi-head latent attention, in the multi-query mode of that layer, because each key-value entry must be shared across several queries for computational efficiency (Section 2.1). The released implementation is linked from the paper as `https://huggingface.co/deepseek-ai/DeepSeek-V3.2-Exp/tree/main/inference`.
- **Cost.** The paper reports that DSA reduces the core attention complexity of the main model from $O(T^2)$ to $O(T k)$, with $k \ll T$, while the lightning indexer still has a complexity of $O(T^2)$ and requires much less computation than MLA in DeepSeek-V3.1-Terminus (Section 2.3). The growth with the sequence length of the layer as a whole is therefore still quadratic; the saving is in the constant and in the core attention. The indexer has a small number of heads and can be run in FP8 (Section 2.1).
- **Training the indexer.** In a dense warm-up stage the model keeps dense attention and trains only the indexer, with a KL-divergence loss to the sum of the main attention scores over heads, L1-normalized along the sequence; the warm-up uses a learning rate of $10^{-3}$ for 1000 steps of 16 sequences of 128K tokens, 2.1B tokens in all. The sparse training stage then selects 2048 key-value tokens per query token, keeps the same alignment loss on the selected set, and trains the whole model for 15000 steps of 480 sequences of 128K tokens, 943.7B tokens (Sections 2.1.1, Equations 3 and 4). The indexer input is detached from the computational graph, so the indexer is optimized by its own loss and the main model by the language-modeling loss alone.
- **Symbols.** The paper writes the token vectors and the indexer vectors in bold, `h_t`, `q^I_{t,j}`, `k^I_s` and `c_s`, and writes `L` for the sequence length. This note uses $h$, $q_j$, $g$, $c$ and $T$.
- **What the definition does not say.** The paper does not state the number of indexer heads $J$, the dimension of an indexer query and key, or how the selected entries are ordered when scores tie; the number of selected tokens is given only for the sparse training stage (2048). The definition is of the layer, not of what a trained layer does with its selection.
