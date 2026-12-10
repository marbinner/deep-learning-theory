---
type: assumption
summary: Every low-rank matrix is measured with approximately the same squared norm as in the matrix itself, with a constant below one fifth.
axis: data
source: "[[bhojanapalli2016global]]"
locator: "Definition 2.1 and Theorem 4.1"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The linear measurement operator $\mathcal{A} : \mathbb{R}^{D \times D} \to \mathbb{R}^{k}$ of [[Matrix factorization regression|matrix sensing]], with $\mathcal{A}(Z)_i = \langle A_i, Z \rangle$, satisfies the **restricted isometry property** of order $2r$ with constant $\delta_{2r}$ when, for every matrix $Z$ of rank at most $2r$,

$$(1 - \delta_{2r}) \lVert Z \rVert_{\mathrm{F}}^2 \le \frac{1}{k} \sum_{i=1}^{k} \langle A_i, Z \rangle^2 \le (1 + \delta_{2r}) \lVert Z \rVert_{\mathrm{F}}^2 .$$

The constant is below one fifth: $\delta_{2r} < 1/5$.

```quote
Measurement operator $\mathcal{A}:\mathbb{R}^{n\times n}\to\mathbb{R}^{m}$ (with rows $\bm{A}_{i}$, $i=1,\cdots,m$) satisfies $(r,\delta_{r})$ RIP if for any $n\times n$ matrix $\bm{X}$ with rank $\leq r$, $$(1-\delta_{r})\|\bm{X}\|_{F}^{2}\leq\frac{1}{m}\sum_{i=1}^{m}\left\langle\bm{A}_{i},\bm{X}\right\rangle^{2}\leq(1+\delta_{r})\|\bm{X}\|_{F}^{2}.$$
```

> [!notation]
> - $\delta_{2r}$ — the constant of the restricted isometry property of order $2r$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source writes the side of the matrix as `n` and the number of measurements as `m`; this note writes $D$ and $k$, as [[Matrix factorization (definition)]] does.
- The source defines the property of order $r$; the theorems need order $2r$, so this note states it for $2r$. The noiseless theorem needs $\delta_{2r} < 1/5$, and the theorem on the curvature at critical points needs $\delta_{2r} < 1/10$, which implies it.
- The property is on the measurement operator alone. It holds with high probability for random Gaussian measurements when the number of measurements is a constant multiple of $D r$, the number of degrees of freedom of a rank-$r$ matrix ([[bhojanapalli2016global]], Section 2).
