---
type: definition
kind: procedure
family: token-mixer
axis: architecture
summary: A multi-head attention layer projects the queries, keys and values with several learned linear maps, applies scaled dot-product attention on each projection in parallel, and concatenates and projects the results.
source: "[[vaswani2017attention]]"
locator: "Section 3.2.2"
review: draft
---

A **multi-head attention** layer takes one matrix of queries $Q$, one of keys $C$ and one of values $V$ (the symbols of [[Scaled dot-product attention]]) and computes

$$\mathrm{MultiHead}(Q, C, V) = \mathrm{Concat}(\mathrm{head}_{1}, \dots, \mathrm{head}_{h})\, P^{\mathrm{out}},$$

$$\mathrm{head}_{i} = \mathrm{Attention}(QP_{i}^{\mathrm{q}},\; CP_{i}^{\mathrm{k}},\; VP_{i}^{\mathrm{v}}),$$

where each $\mathrm{head}_{i}$ is a scaled dot-product attention on its own projections, and $P_{i}^{\mathrm{q}}, P_{i}^{\mathrm{k}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{key}}}$, $P_{i}^{\mathrm{v}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{value}}}$ and $P^{\mathrm{out}} \in \mathbb{R}^{h d_{\text{value}} \times d_{\text{model}}}$ are the learned projections; $P^{\mathrm{out}}$ stands for what the source writes `W^O`. The heads run in parallel, and their outputs are concatenated and projected once more. In the original model $h = 8$ and $d_{\text{key}} = d_{\text{value}} = d_{\text{model}}/h = 64$, so that the total cost is similar to single-head attention with the full dimension.

> [!notation]
> - $h$ — the number of heads of a multi-head attention layer.
> - $d_{\text{model}}$ — the dimension of the token vectors that the layer acts on, and of its input and output. The source writes `d_model`.
> - $\mathrm{head}_{i}$ — the scaled dot-product attention on the $i$-th set of projections.
> - $P$ — the learned projections of the layer, indexed by the head: $P_{i}^{\mathrm{q}}$, $P_{i}^{\mathrm{k}}$ and $P_{i}^{\mathrm{v}}$ project the queries, keys and values of head $i$, and $P^{\mathrm{out}}$ projects the concatenated head outputs. The source writes `W_i^Q`, `W_i^K`, `W_i^V` and `W^O`.
> - $\mathrm{MultiHead}$ — the multi-head attention of the three matrices: the map this note defines.
> - $\mathrm{Concat}$ — the concatenation of the head outputs along their coordinates.

```quote
Instead of performing a single attention function with $d_{\text{model}}$-dimensional keys, values and queries, we found it beneficial to linearly project the queries, keys and values $h$ times with different, learned linear projections to $d_{k}$, $d_{k}$ and $d_{v}$ dimensions, respectively. [...] On each of these projected versions of queries, keys and values we then perform the attention function in parallel, yielding $d_{v}$-dimensional output values. These are concatenated and once again projected, resulting in the final values, as depicted in Figure 2. [...] Multi-head attention allows the model to jointly attend to information from different representation subspaces at different positions. With a single attention head, averaging inhibits this.
```

## Remarks

- The paper's reading of the heads is that they let the model attend to information from different representation subspaces at different positions; a single head's averaging inhibits this. Its variation study reports that one head is 0.9 BLEU worse than the best setting and that too many heads also hurts (Table 3, row (A)).
- The same layer is used in three places in the original model: encoder self-attention, decoder masked self-attention, and encoder-decoder attention, where the queries come from the decoder and the keys and values from the encoder output (Section 3.2.3).
- The definition does not say how the queries and keys are built from the tokens; in the original model they are linear maps of the layer input plus the positional encodings, and what a trained head does with them is the subject of the planned page on the [[Attention mechanism|attention mechanism]].