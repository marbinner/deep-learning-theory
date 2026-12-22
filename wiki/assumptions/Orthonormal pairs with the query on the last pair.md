---
type: assumption
summary: Items, labels and position vectors of the lookup task are orthonormal, the query repeats the item of the last pair, and the number of pairs is large.
axis: [data, regime]
source: "[[musat2025emergence]]"
locator: "Assumptions 7 and 8, Theorem 2"
review: draft
---

In [[In-context lookup of item-label pairs with isotropic embeddings|in-context lookup]] with $N$ pairs, all items, labels and position vectors of a sequence have norm one and are orthogonal to each other, which needs dimension $d\geq2N$. The query repeats the item of the last pair of the context, so the target is the token just before it. The number of pairs $N$ is large.

```quote
We assume that the query item always refers to the last item-label pair present in the sequence, or $q=N$. Note that even if the target label’s position is fixed, a full induction head is still required: the model cannot directly attend to specific positions because positional embeddings are randomly generated and carry no explicit location information.
```

> [!notation]
> - $N$ — the number of item-label pairs in the context.

## Remarks

- The source motivates orthonormal inputs by whitening, or by independent Gaussian vectors in a very large dimension.
- The query is always next to its answer, so results under this condition say nothing about how the distance between a token and its repeat matters.
