---
type: definition
kind: object
family: positional-encoding
summary: A learned scalar added to each attention logit, chosen by a bucket of the offset between the query and the key, which is how the T5 transformer encodes position.
axis: architecture
source: "[[raffel2020exploring]]"
locator: "Section 2.1"
scheme: bias
learned: yes
applied-to: attention-logits
review: draft
---

The **T5 relative position bias** is the position signal of the T5 transformer: instead of a fixed embedding for each position, a learned scalar is added to each attention logit, chosen by the offset between the query and the key. The bias of the pair of a query at position $\mathrm{pos}_{\mathrm{q}}$ and a key at position $\mathrm{pos}_{\mathrm{k}}$ is

$$\Gamma_{\mathrm{pos}_{\mathrm{q}}, \mathrm{pos}_{\mathrm{k}}} = \rho_{\kappa(\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}})},$$

where $\rho_1, \dots, \rho_{32}$ are the learned scalars, one for each bucket, and $\kappa$ sends an offset to its bucket. The buckets cover offsets whose ranges increase in size logarithmically up to an offset of $128$, and every offset beyond $128$ is assigned to the same bucket; the $32$ parameters of an attention head are shared across all layers, and each head of a layer has its own. A given layer is thus insensitive to relative position beyond $128$ tokens, and the paper notes that subsequent layers can build a sensitivity to larger offsets by combining local information from previous layers.

> [!notation]
> - $\mathrm{pos}_{\mathrm{q}}$ — the position of the query token in the sequence.
> - $\mathrm{pos}_{\mathrm{k}}$ — the position of the key token in the sequence.
> - $\Gamma$ — the bias added to the attention logit of a pair of a query and a key: $\Gamma_{\mathrm{pos}_{\mathrm{q}}, \mathrm{pos}_{\mathrm{k}}}$ is the bias of the pair at $\mathrm{pos}_{\mathrm{q}}$ and $\mathrm{pos}_{\mathrm{k}}$.
> - $\rho_k$ — the learned bias of bucket $k$, for $k = 1, \dots, 32$.
> - $\kappa$ — the bucket of a key–query offset: the map that sends the offset to one of the $32$ buckets.

```quote
While the original Transformer used a sinusoidal position signal or learned position embeddings, it has recently become more common to use relative position embeddings (Shaw et al., 2018; Huang et al., 2018a). Instead of using a fixed embedding for each position, relative position embeddings produce a different learned embedding according to the offset between the “key” and “query” being compared in the self-attention mechanism. We use a simplified form of position embeddings where each “embedding” is simply a scalar that is added to the corresponding logit used for computing the attention weights. For efficiency, we also share the position embedding parameters across all layers in our model, though within a given layer each attention head uses a different learned position embedding. Typically, a fixed number of embeddings are learned, each corresponding to a range of possible key-query offsets. In this work, we use $32$ embeddings for all of our models with ranges that increase in size logarithmically up to an offset of $128$ beyond which we assign all relative positions to the same embedding.
```

## Remarks

- The paper calls each bucket's learned scalar an "embedding", though it is a single number added to a logit; the quote keeps the paper's word.
- The source describes the bias as a function of the offset between the key and the query and does not fix its sign; this note writes the offset as $\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}$, and the choice of sign is this note's.
- The source states the bucket ranges only as increasing in size logarithmically up to an offset of $128$, and gives no formula for their boundaries; the map $\kappa$ is therefore not written in closed form here.
- The paper does not ablate the scheme: it says that the architectural changes are orthogonal to the experimental factors it studies and that their impact is left for future work.
