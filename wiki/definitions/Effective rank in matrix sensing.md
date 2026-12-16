---
type: definition
kind: quantity
summary: The smallest rank of a positive semidefinite matrix that is infinitesimally close to a given positive semidefinite matrix.
source: "[[eftekhari2020limitations]]"
locator: "Definition 2.1"
review: draft
---

For a positive semidefinite matrix $Z$, the **effective rank** in the sense of [[eftekhari2020limitations]] is the smallest integer $r$ such that there exists a positive semidefinite matrix $Z_r$ of rank at most $r$ that is infinitesimally close to $Z$: for an infinitesimal $\varepsilon > 0$,

$$\lVert Z - Z_r \rVert_{\mathrm{F}} \le \varepsilon \lVert Z \rVert_{\mathrm{F}} .$$

The effective rank is at most the ordinary rank, $\operatorname{effrank}(Z) \le \operatorname{rank}(Z)$.

```quote
The effective rank of a PSD matrix $X$, denoted throughout by $\mathrm{effrank}(X)$, is the smallest integer $r$ such that there exists a PSD matrix $X_{r}$, of rank at most $r$, that is infinitesimally close to $X$. In particular, $\|X-X_{r}\|_{\mathrm{F}}\leq\epsilon\|X\|_{\mathrm{F}}$ for an infinitesimal $\epsilon$. The effective rank and (standard) rank are related as $\mathrm{effrank}\leq\mathrm{rank}$.
```

> [!notation]
> - $Z$ — the positive semidefinite matrix whose effective rank is defined.
> - $r$ — the rank bound of the approximating matrix.
> - $\varepsilon$ — the infinitesimal relative tolerance.
> - $\mathrm{F}$ — the label of the Frobenius norm.
> - $\operatorname{effrank}(Z)$ — the effective rank of $Z$: the smallest such $r$.

## Remarks

- The source writes the matrix as `X`, the rank as `r`, the approximating matrix as `X_r` and the infinitesimal tolerance as `\epsilon`; this note writes $Z$, $r$, $Z_r$ and $\varepsilon$ in the notation of [[Matrix factorization regression]].
- This is not the spectral-entropy measure of [[Effective rank of a matrix (definition)]]; the two share a name but the source defines this one as a smallest approximating rank.
- The source says the distinction from the ordinary rank is only for technical correctness (after Definition 2.1), and that only the effective rank is of statistical significance ([[eftekhari2020limitations]], Remark 3.4).
