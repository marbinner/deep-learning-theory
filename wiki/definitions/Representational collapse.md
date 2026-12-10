---
type: definition
kind: property
summary: A representation has collapsed when it maps every input to the same vector, so it carries no information about which input it was given.
source: "[[tian2021dynamics]]"
locator: "Section 1"
review: draft
---

A representation **collapses** when every input is mapped to the same vector: there is a $c$ such that the representation gives $c$ for every input $x$. The representation then says nothing about the input, and any downstream task read from it gets the same answer for every example. In the [[Linear self-supervised model with a predictor]] the online map is bias-free, so collapse means $W^{(1)} = 0$ and every embedding is the zero vector.

```quote
Minimizing differences between positive pairs encourages modeling invariances, while contrasting negative pairs is thought to be required to prevent representational collapse (i.e., mapping all data to the same representation).
```

> [!notation]
> - $c$ — the vector that a collapsed representation gives to every input.

## Remarks

- The source calls this *representational collapse* and gives the parenthetical definition "mapping all data to the same representation", which is the definition used here.
- [[Dimensional collapse]] is a different failure: the embeddings occupy a lower-dimensional subspace than the space available, and they need not all be equal. A collapsed representation is the extreme case in which that subspace has dimension zero.
- In a model with a bias, collapse can be to a nonzero constant; the bias-free linear model of the source has no such constant, so there it is the zero map.
