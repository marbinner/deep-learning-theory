---
type: assumption
summary: The training set is balanced over k classes, and every input has l2 norm at most one.
axis: [data, target]
source: "[[wang2023plateau]]"
locator: "Theorem 1, Section 3"
review: draft
---

The training set is a $k$-class balanced dataset: every class has the same number of examples, each labelled with its class among the $k$ classes, and every input $x_i$ satisfies $\lVert x_i \rVert_2 \le 1$.

```quote
On a $k$-class balanced dataset whose inputs have $\ell_{2}$ norm at most $1$
```

## Remarks

- This is the data condition of [[wang2023plateau]], Theorem 1. The source uses it together with the output width equal to $k$ in [[Fully connected network with identity or rectified linear activation and a last-layer bias]].
- It does not require the classes to have orthogonal features; orthogonality appears in the source's separate homogeneous-weight model (Section 4).
