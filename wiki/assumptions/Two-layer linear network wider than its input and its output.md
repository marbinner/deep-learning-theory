---
type: assumption
summary: The hidden layer of a two-layer linear network has more units than the input has entries and more than the output has.
axis: [architecture, regime]
source: "[[tao2026when]]"
locator: "Theorem 3.1 and Corollary 3.11"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

A [[deep linear network (definition)|linear network]] with $L = 2$ has a width $m > \max(c, d)$, where $c$ is the output and $d$ the input dimension.

```quote
Let $r>\max(n,m)$. For any jointly absolutely continuous initialization law on the full factor space, properties (O) and (I) have probability zero if $(n,m)\neq(1,1)$.
```

## Remarks

- The width need not be large: one unit more than the larger dimension is enough. The condition is not a limit.
