---
type: assumption
summary: Training starts from a small multiple of the identity matrix, and the statement is about the limit as the multiple goes to zero.
axis: initialization
source: "[[gunasekar2017implicit]]"
locator: "Theorem 1"
implies: ["[[Full-rank initialization at vanishing scale]]"]
uses: ["[[Matrix factorization regression]]"]
review: draft
---

In [[matrix factorization regression]] the matrix $Z = UU^\top$ starts at $\alpha I$, a multiple $\alpha > 0$ of the identity. A statement under this condition is about the limit, as $\alpha \to 0$, of what training converges to.

> [!notation]
> - $\alpha$ — the scale of the initial matrix.

```quote
In the case where matrices $\left\{A_{i}\right\}_{i=1}^{m}$ commute, if $\widehat{X}=\lim_{\alpha\to 0}X_{\infty}(\alpha I)$ exists and is a global optimum for (1) with $\mathcal{A}(\widehat{X})=y$, then
```

## Remarks

The identity has full rank, so this is one case of [[full-rank initialization at vanishing scale]].
