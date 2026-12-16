---
type: definition
kind: quantity
summary: The largest number of vectors of a set such that every subset of that many is linearly independent.
source: "[[mahdavi2024memorization]]"
locator: "Definition 1"
review: draft
---

The **Kruskal rank** of a finite set of vectors is the largest number of vectors $k$ such that every subset of $k$ vectors of the set is linearly independent.

```quote
Kruskal Rank of a set of vectors is the largest number $i$ such that every subset of size $i$ is linearly independent.
```

## Remarks

- The Kruskal rank of $m$ vectors in $\mathbb{R}^d$ is at most $\min(m,d)$. The source calls a set with the maximal possible rank $d$ *in general position* (Definition 2); [[mahdavi2024memorization]] uses the weaker requirement that the rank be at least the context length, which is smaller than $d$.
