---
type: definition
kind: object
family: token-mixer
variant-of: "[[Multi-query attention]]"
summary: "Attention in which the query heads are divided into groups, and the heads of each group share one key head and one value head."
axis: architecture
source: "[[ainslie2023gqa]]"
locator: "Section 2.2"
mechanism: softmax-attention
cost-in-length: quadratic
state: growing
key-value-sharing: grouped
review: draft
---

A **grouped-query attention** layer is a [[Multi-head attention]] layer whose $h$ query heads are divided into $G$ groups, with one key head and one value head shared by the heads of each group. Head $i$ keeps a query projection of its own and uses the key and value projections of its group, so that it computes

$$\mathrm{head}_{i} = \operatorname{softmax}\!\left(\frac{Q P_{i}^{\mathrm{q}} \,(C P_{g}^{\mathrm{k}})^\top}{\sqrt{d_{\text{key}}}}\right) V P_{g}^{\mathrm{v}},$$

with the queries $Q$, keys $C$, values $V$ and projections $P$ of [[Scaled dot-product attention]] and [[Multi-head attention]], where $P_{i}^{\mathrm{q}}$ is the query projection of head $i$ and $P_{g}^{\mathrm{k}}$, $P_{g}^{\mathrm{v}}$ are the key and value projections of the group $g$ that head $i$ belongs to. With $G = 1$ all query heads share one key head and one value head, which is [[Multi-query attention]]; with $G = h$ every head has its own, which is multi-head attention.

> [!notation]
> - $G$ — the number of groups of query heads of a grouped-query attention layer.
> - $g$ — the group that a query head belongs to, from $1$ to $G$.

```quote
Grouped-query attention divides query heads into $G$ groups, each of which shares a single key head and value head. GQA-g refers to grouped-query with $G$ groups. GQA-$1$, with a single group and therefore single key and value head, is equivalent to MQA, while GQA-h, with groups equal to number of heads, is equivalent to MHA. [...] When converting a multi-head checkpoint to a GQA checkpoint, we construct each group key and value head by mean-pooling all the original heads within that group.
```

## Remarks

- The name is the source's `GQA-g` for $G$ groups; the wiki writes the number of groups as $G$ and the number of query heads as $h$. The source's `MQA` and `MHA` are multi-query attention and multi-head attention.
- The layer keeps the number of query heads and shrinks only the key and value heads: the key-value cache of a decoding step holds one key head and one value head per group in place of one per query head. The paper reports that, uptrained for 5% of its original pre-training steps, a T5-XXL model with 8 groups reaches quality close to multi-head attention at speed close to multi-query attention (Section 3.2, Table 1).
- The paper applies it to the decoder self-attention and cross-attention of an encoder-decoder model, and not to the encoder self-attention, whose representations are computed in parallel (Sections 2.2 and 3.1).
