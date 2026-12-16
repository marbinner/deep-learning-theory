---
type: assumption
axis: initialization
summary: "The query, key and value matrices of the normalized attention dynamics are all the identity matrix."
source: "[[karagodin2025normalization]]"
locator: "Theorem 4.1"
review: draft
---

In the [[Normalized attention dynamics|normalized attention dynamics]], the query matrix $Q$, the key matrix $C$ (the source writes `K`) and the value matrix $V$ are all the $d \times d$ identity matrix:

$$Q = C = V = I_d.$$

This fixes the weight parameterization of the flow; the token initialization is restricted separately by [[Symmetric orthogonal token initialization]].

```quote
#### Theorem 4.1 .

Consider the normalized attention dynamics (NA) with $Q=K=V=I_{d}$ initialized at a symmetric orthogonal configuration, i.e. $\langle\theta_{j}(0),\theta_{k}(0)\rangle=\delta_{jk}$ and $r_{j}(0)=r_{0}$ for all $j$.
```

## Remarks

- The condition restricts the parameterization and not the data or the algorithm; the source states it for the normalized attention dynamics in Theorem 4.1.
