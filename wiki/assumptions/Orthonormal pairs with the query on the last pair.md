---
type: assumption
summary: Items and labels of the lookup task are orthonormal, and so are its position vectors, the query repeats the item of the last pair, and the number of pairs is large.
axis: [data, regime]
source: "[[musat2025emergence]]"
locator: "Assumptions 7 and 8, Theorem 2"
review: draft
---

In [[In-context lookup of item-label pairs with isotropic embeddings|in-context lookup]] with $N$ pairs, all vectors have norm one. The $2N$ items and labels of a sequence are orthogonal to each other. So are its $2N$ position vectors, those of the items and those of the labels. This needs dimension $d\geq2N$. The query repeats the item of the last pair of the context, so the target is the token just before it. The number of pairs $N$ is large.

```quote
We assume that all items, labels, and positional embeddings are orthogonal and have unit norm. [...] We assume that the query item always refers to the last item-label pair present in the sequence, or $q=N$. Note that even if the target label’s position is fixed, a full induction head is still required: the model cannot directly attend to specific positions because positional embeddings are randomly generated and carry no explicit location information.
```

> [!notation]
> - $N$ — the number of item-label pairs in the context.

## Remarks

- The source motivates orthonormal inputs by whitening, or by independent Gaussian vectors in a very large dimension.
- The query is always next to its answer, so results under this condition say nothing about how the distance between a token and its repeat matters.
