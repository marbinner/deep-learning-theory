---
type: definition
kind: object
family: token-mixer
variant-of: "[[Multi-head attention]]"
summary: A multi-head attention layer in which all query heads share one key head and one value head, which shrinks the key and value tensors that incremental decoding must reload at every step.
axis: architecture
source: "[[shazeer2019fast]]"
locator: "Section 3"
mechanism: softmax-attention
cost-in-length: quadratic
state: growing
key-value-sharing: multi-query
review: draft
---

A **multi-query attention** layer is a [[Multi-head attention]] layer whose $h$ query heads share one key head and one value head: head $i$ keeps its own query projection $P_{i}^{\mathrm{q}}$ and computes

$$\mathrm{head}_{i} = \operatorname{softmax}\!\left(\frac{Q P_{i}^{\mathrm{q}} \,(C P_{\mathrm{k}})^\top}{\sqrt{d_{\text{key}}}}\right) V P_{\mathrm{v}},$$

with the queries $Q$, keys $C$, values $V$ and projections $P$ of [[Scaled dot-product attention]] and [[Multi-head attention]], but a single shared key projection $P_{\mathrm{k}}$ and value projection $P_{\mathrm{v}}$ in place of the per-head $P_{i}^{\mathrm{k}}$ and $P_{i}^{\mathrm{v}}$, so that the head outputs are concatenated and projected once more by $P^{\mathrm{out}}$ as in multi-head attention. The shared projections have no head index: the keys and values of the layer are one matrix each, of $n_{\text{key}}$ rows, instead of one per head.

> [!notation]
> - $P_{\mathrm{k}}$ — the single key projection of a multi-query attention layer, shared by all $h$ heads, in $\mathbb{R}^{d_{\text{model}} \times d_{\text{key}}}$; the source writes `P_k`.
> - $P_{\mathrm{v}}$ — the single value projection of a multi-query attention layer, shared by all $h$ heads, in $\mathbb{R}^{d_{\text{model}} \times d_{\text{value}}}$; the source writes `P_v`.

```quote
Multi-head attention consists of multiple attention layers (heads) in parallel with different linear transformations on the queries, keys, values and outputs. Multi-query attention is identical except that the different heads share a single set of keys and values.
```

## Remarks

- The name is the source's own; the source writes `multi-query attention`, and its code removes the heads dimension from `K`, `V`, `P_k` and `P_v` while keeping it in the queries. The wiki follows the projections $P$ and the keys $C$ of [[Multi-head attention]] and writes the shared key and value projections $P_{\mathrm{k}}$ and $P_{\mathrm{v}}$, which the source's code names `P_k` and `P_v`.
- The layer keeps the number of query heads and shrinks only the key and value heads: the keys and values are one matrix each, of one key head and one value head per position, instead of one per query head. The source's analysis of incremental decoding, under its simplifying assumptions — the number of query positions equal to the number of key-value positions, the key and value dimensions equal to the input dimension over the number of heads, and the number of positions at most the input dimension (Section 2.3.1) — reports that the ratio of memory access to arithmetic operations loses the factor of the number of heads from the term that reloads the keys and values at each step, the ratio $\Theta(n/d + 1/b)$ of multi-head attention becoming $\Theta(1/d + n/(dh) + 1/b)$ (Sections 2.4.1 and 3.1).
- On WMT 2014 English-German translation the source reports that a 211-million-parameter multi-query model reaches 26.5 dev BLEU against 26.7 for a parameter-matched multi-head baseline, with a decoder step of 3.9 ms against 47 ms (Tables 1 and 2, Section 4.2 and 4.3); on the Billion-Word Language Modeling Benchmark a multi-query model reaches a dev per-word perplexity of 30.2 against 29.9 for the baseline (Table 3). The experiments replace every attention layer of the encoder-decoder model, encoder self-attention included (Section 4.1).
- Grouped-query attention, whose entry is `variant-of` this one, generalizes the layer by dividing the query heads into groups that each keep their own key and value head; multi-query attention is the case of a single group.
