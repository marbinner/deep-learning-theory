---
type: assumption
axis: initialization
summary: "The query and key matrices are fixed and the value matrix is tied to their product, V = Q^T C = C^T Q."
source: "[[karagodin2025normalization]]"
locator: "Theorem 3.1"
review: draft
---

In the [[Normalized attention dynamics|normalized attention dynamics]], the query matrix $Q$, the key matrix $C$ (the source writes `K`) and the value matrix $V$ satisfy

$$V = Q^\top C = C^\top Q,$$

so the value matrix is tied to the query-key product. The identity choice $Q = C = V = I_d$ is a special case.

```quote
In fact, this result holds not only for $Q^{t}=K^{t}=V^{t}=I_{d}$ but more generally for $Q^{t}=Q,K^{t}=K$, and $V^{t}=V=Q^{\top}K=K^{\top}Q$ as in Sander et al. (2022).
```

## Remarks

- The condition restricts the parameterization and not the data or the algorithm; [[Identity query, key and value matrices]] is the identity special case.
- The source introduces this extension immediately after the identity-weight statement of Theorem 3.1 ([[karagodin2025normalization]]).
