---
type: assumption
summary: At the first step considered, the key-query matrices and the output map lie in the invariant manifold of inductive reasoning.
axis: initialization
source: "[[musat2026invariant]]"
locator: "Corollary 1"
review: draft
---

The trained weights at the first step considered lie in the [[Invariant manifold of inductive reasoning|invariant manifold of inductive reasoning]]: every key-query matrix and the output map are linear combinations of the elementary actions that define it.

```quote
In other words, the weight structure described above is preserved during training with gradient descent.
```

## Remarks

- [[Zero initialization]] of the trained matrices meets the condition, because the set is a linear space. Independent random entries do not: the set has a fixed small dimension while the number of entries grows with the width.
