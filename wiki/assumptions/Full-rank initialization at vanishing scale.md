---
type: assumption
summary: Training starts from a small multiple of a fixed matrix of full rank, and the statement is about the limit as the multiple goes to zero.
axis: initialization
source: "[[gunasekar2017implicit]]"
locator: "Section 3, Conjecture"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

In [[matrix factorization regression]] the matrix $Z = UU^\top$ starts at $\alpha Z_0$, where $Z_0$ is a fixed matrix of full rank and $\alpha > 0$. A statement under this condition is about the limit, as $\alpha \to 0$, of what training converges to.

> [!notation]
> - $Z_0$ — the initial matrix, taken to be full rank.
> - $\alpha$ — the scale of the initial matrix.

```quote
Requiring a full-rank initial point demands a full dimensional $d=n$ factorization in (2).
```

## Remarks

- A starting point of full rank needs a factor with as many columns as rows, $r = D$.
- The source writes the initial matrix as `X_{\textrm{init}}`.
