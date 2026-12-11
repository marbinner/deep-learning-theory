---
type: definition
kind: object
summary: The one-layer transformer of the scan-and-snap analysis, a softmax self-attention layer and one decoder layer with no positional encoding.
axis: architecture
source: "[[tian2023scan]]"
locator: "Section 3 and Assumption 1"
uses: ["[[Attention map]]", "[[Scaled dot-product attention]]"]
review: draft
---

The **one-layer transformer without positional encoding** is the model of [[tian2023scan]]: one self-attention layer with a single head and a softmax over the context positions, followed by one decoder layer that maps the attention output to scores over the next token. The model has no positional encoding, so its attention can depend on the multiset of context tokens and not on their order. The values of the attention layer are normalised before the decoder sees them.

```quote
Given a sequence $\{x_{1},\ldots,x_{T},x_{T+1}\}$, the embedding after $1$-layer self attention is: [...] Here $b_{tT}$ is the normalized self-attention weights ($\sum_{t=1}^{T-1}b_{tT}=1$). [...] We consider (a) no positional encoding, (b) The input sequence is long ($T\rightarrow+\infty$) and (c) The decoder layer learns much faster than the self-attention layer (i.e., $\eta_{Y}\gg\eta_{Z}$).
```

## Remarks

- The source reparameterizes the model by two token-pair matrices: the decoder logits and the self-attention logits, and studies their gradient dynamics instead of the parameters of the embedding, key, query and value matrices.
- The source masks the weight that the query token gives to itself, as in a causal attention layer; no other position is masked.
- The model is one layer and one head. The source says that multiple heads behave as several single-head models with different initializations, but it does not analyze that case.