---
type: definition
kind: quantity
summary: The expected squared norm of the difference between an edited representation and the original, measured in a positive semi-definite inner product.
source: "[[belrose2023leace]]"
locator: "Section 4.1"
review: draft
---

For an erasure function $r$ and jointly distributed representation $x$, the **mean squared edit distance** under a positive semi-definite matrix $M$ is

$$\mathbb{E}\lVert r(x) - x \rVert_M^2 := \mathbb{E}\big[(r(x) - x)^\top M (r(x) - x)\big],$$

where the right-hand side is the squared semi-norm of the vector $r(x)-x$ in the inner product defined by $M$.

```quote
We operationalize the notion of a small edit in terms of the mean squared norm $\mathbb{E}\|r({\mathrm{X}})-{\mathrm{X}}\|^{2}_{\mathbf{M}}$ defined by some positive-definite inner product $\mathbf{M}$ [...]
```

> [!notation]
> - $r$ — an erasure function from a representation to an edited representation.
> - $M$ — the positive semi-definite matrix that defines the inner product in which the edit is measured.

## Remarks

- The source considers the Euclidean norm with $M=I$ and the Mahalanobis norm with $M=\Sigma^{+}$, and notes that its optimal erasure minimizes the mean squared edit distance for every such inner product at once (Section 4.1 and Theorem 4.2).
- The source introduces the quantity to state the optimality of [[Least-squares concept erasure]].
