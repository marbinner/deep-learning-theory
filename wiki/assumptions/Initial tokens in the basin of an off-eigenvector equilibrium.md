---
type: assumption
axis: data
summary: "The initial tokens lie in the open basin of an off-eigenvector attracting equilibrium of the causal self-attention flow."
source: "[[yi2026attention]]"
locator: "Theorem 3.1"
review: draft
---

The initial token configuration of the [[Causal self-attention flow|causal self-attention flow]] is chosen in a nonempty open subset of the product of spheres from which the token whose direction is not the leading eigenvector of the value matrix converges to the off-eigenvector equilibrium direction. The source proves that this basin is open for the explicit configuration of Theorem 3.1 and for its extensions to all dimensions and token counts.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.

```quote
(All dimensions and lengths.) For $d\geq 3$, append to $V$ distinct eigenvalues $\nu_{3},\dots,\nu_{d}\in(0,3)$ and to
$A$ arbitrary diagonal entries (positive ones keep $A_{1},A_{2}$ positive definite). Then $(e_{1},q)$, with $q$ embedded in the first two coordinates, remains a
hyperbolic sink of the two-token system. For every $n\geq 2$ the first two tokens do not depend on the others, so the
set of initializations of $n$ tokens with $x_{2}(t)\to q$ contains an open set.
```

## Remarks

- The condition is on the initial token directions. The source's open basin is not small: for the two-token system with the first token held at the leading eigenvector, the off-axis sinks attract a positive fraction of initial angles (Remark 3.2 of the source).
- The result is stated for the causal self-attention flow with the explicit score and value matrices of Theorem 3.1, not for arbitrary matrices.
