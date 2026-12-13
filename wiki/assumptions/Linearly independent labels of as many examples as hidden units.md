---
type: assumption
summary: Some set of training examples, as many as the network has hidden units, has linearly independent label vectors, which needs at least as many outputs as hidden units.
axis: target
source: "[[nguyen2021note]]"
locator: "Theorem 4.1, condition (i)"
review: draft
---

The labels $y_i$ are vectors, and there is a set of $m$ training examples, $m$ the width of the hidden layer, whose labels are linearly independent. The labels must then have at least $m$ coordinates, so the network has at least as many outputs as hidden units.

```quote
there exists $n_{1}$ samples indexed by the subset $\mathcal{I}\subseteq[n_{1}]$ with $\left|\mathcal{I}\right|=n_{1}$, such that $\left\{Y_{i:}\right\}_{i\in\mathcal{I}}$ are linearly independent
```

## Remarks

The source writes the width as `n_1` and the matrix of labels as `Y`, one row per example. Its statement writes the index set as a subset of `[n_1]`; the proof only uses that it is a set of `n_1` training examples.
