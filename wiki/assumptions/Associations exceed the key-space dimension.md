---
type: assumption
summary: The number of associations a linear attention layer stores exceeds the dimension of the space its keys live in, so orthogonal keys cannot separate them all.
axis: regime
source: "[[schlag2021linear]]"
locator: "Section 4.1, Capacity Limitation"
review: draft
---

A [[Linear attention model (definition)|linear attention layer]] stores its associations additively, one outer product of a key and a value per association, and retrieves by a matrix-vector product. This condition is on the sizes of that store: the number of associations exceeds the dimension of the space the keys live in, so not all of them can be pairwise orthogonal, and retrieval of one key returns a linear combination of several values — the overcapacity regime of [[schlag2021linear]], Section 4.1. The source states the condition for a sequence longer than the key dimension; each token of the sequence writes one association, so a longer sequence stores more associations.

```quote
With keys embedded in a $d_{\text{dot}}$ space, there cannot be more than $d_{\text{dot}}$ orthogonal vectors. That is, storing more than $d_{\text{dot}}$ associations will result in a retrieval error. In linear Transformers, when the length of the sequence is longer than $d_{\text{dot}}$, the model might be in such an overcapacity regime.
```

## Remarks

- The condition bounds the count of associations, not their values: keys that happen to be near-orthogonal stay retrievable below the bound, and the source's argument is about what the count forces, not a bound on the error.
- The source grounds the argument in Smolensky (1990), Theorems 3.3 and 3.1 on crosstalk and retrieval error in tensor-product representations, which treat a priori constructed representations; the source notes that the fast-weight memories of a linear Transformer learn all their vectors instead.
