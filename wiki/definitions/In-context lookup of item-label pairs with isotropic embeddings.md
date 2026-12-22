---
type: definition
kind: object
axis: [data, target]
summary: "A sequence of item-label pairs with random position vectors and a final query item whose label is the target; the joint distribution does not change when items, labels or positions are rotated."
source: "[[musat2025emergence]]"
locator: "Section 3.1.1 and Assumption 3"
review: draft
---

A sequence has $N$ pairs of an item $x_i\in\mathbb R^d$ and a label $y_i\in\mathbb R^d$, and ends with a query item $x_k$ that repeats one of the items. The target is its label $y_k$. The item of pair $i$ is joined to a random position vector $\xi_i$ and the label to $U\xi_i$, where $U$ is a fixed matrix that exchanges the first and the second half of a vector. This link between the two position vectors is all that says which label belongs to which item. The query has no position vector. The task is **in-context lookup**. The data are **isotropic**: the distribution of all items, labels and positions stays the same when the items and labels are multiplied by one orthogonal matrix, or the position vectors by another.

```quote
We assume that the data distribution is invariant to orthogonal transformations of items, labels, and positional embeddings:
```

> [!notation]
> - $N$ — the number of item-label pairs in the context. Here $x_i$ and $y_i$ are the item and the label of pair $i$ of one sequence.
> - $\xi_i$ — the random position vector of pair $i$.
> - $U$ — the fixed matrix that takes the position vector of an item to that of its label; the source calls it a rotation.

## Remarks

- Independent Gaussian items, labels and positions are one example.
- The embeddings are new in every sequence, so nothing about an item or a label can be memorized. The position vectors carry no information on where in the sequence a pair is, only on which label follows which item.
