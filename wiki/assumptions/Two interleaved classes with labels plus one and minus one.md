---
type: assumption
summary: "The dataset has 2N points from two classes ordered in an interleaved manner with labels plus one and minus one."
axis: [data, target]
source: "[[perin2024neural]]"
locator: "Proposition 4"
review: draft
---

The dataset has an even number of points $2N$, with data points from two classes ordered in an interleaved manner with labels $+1$ and $-1$.

```quote
Consider a kernel function and its Gram matrix on a dataset. The dataset has an even number of points $2N$, where the data points are from two classes ordered in an interleaved manner with labels $+1$ and $-1$. Assume that the Gram matrix is circulant on this ordered dataset.
```

> [!notation]
> - $N$ — the number of points in each of the two classes; the dataset has $2N$ points.

## Remarks

- The source states this as part of the setting of Proposition 4, before assuming that the Gram matrix is circulant on the ordered dataset; the circularity condition is [[Kernel with a circulant Gram matrix]].
- The construction with two geometrically interleaved cyclic orbits is one instance of such a dataset.
