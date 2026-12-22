---
type: assumption
summary: The entries of the two initial weight matrices of a two-layer linear network have a joint probability density; they need not be independent.
axis: initialization
source: "[[tao2026when]]"
locator: "Corollary 3.11"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
implies: ["[[Both factors of a two-layer linear network start at full rank]]"]
review: draft
---

The entries of the initial weight matrices $W^{(1)}$ and $W^{(2)}$ of a [[deep linear network (definition)|linear network]] with $L = 2$ are drawn from a distribution on $\mathbb{R}^{(c+d)m}$ that has a density.

```quote
For any jointly absolutely continuous initialization law on the full factor space, properties (O) and (I) have probability zero if $(n,m)\neq(1,1)$. For the scalar pair they have probability one. No independence of the factor entries is required.
```

## Remarks

- Independent Gaussian or uniform entries of any positive scale are examples. A start at zero, a start with orthogonal matrices and a start that is balanced by construction are not.
- Under this law both factors have full rank with probability one, because the matrices of lower rank are the zeros of polynomials and have volume zero.
