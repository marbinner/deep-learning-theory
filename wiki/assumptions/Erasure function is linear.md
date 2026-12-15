---
type: assumption
summary: The erasure function that edits a representation is a linear function of the representation.
axis: algorithm
source: "[[ravfogel2022kernelized]]"
locator: "Section 1"
review: draft
---

An erasure function $r$ edits a representation $x$ by a linear function, $r(x) = P x$ for a matrix $P$ of appropriate size.

```quote
Previous work on concept erasure (Ravfogel et al., 2021) focuses on the linear case, i.e., where $r$ is a linear function.
```

> [!notation]
> - $r$ — an erasure function from a representation to an edited representation.
> - $P$ — the matrix of a linear erasure function.

## Remarks

- The source calls this the linear case and contrasts it with nonlinearly encoded concepts. [[Iterative nullspace projection]] produces such a linear erasure function; [[Least-squares concept erasure]] produces an affine erasure with a generally nonzero bias, which is linear only when the bias is zero.
