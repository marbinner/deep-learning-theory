---
type: assumption
summary: "The data matrix is a standard factor model with bounded population covariance and independent centered entries whose moments slightly above order four are bounded."
axis: data
source: "[[wortsman2026random]]"
locator: "Theorem 1"
review: draft
---

The data matrix has the form $X = Z\Sigma^{1/2} \in \mathbb{R}^{n \times d}$, where $\Sigma \succeq 0$ has bounded operator norm and $Z$ has independent entries with mean $0$, variance $1$, and bounded moments of order $4+\varepsilon$ for some $\varepsilon > 0$.

```quote
Let $X=Z\Sigma^{\frac{1}{2}}\in\mathbb{R}^{n\times d}$, with $\Sigma\succeq 0$, and $\|\Sigma\|_{\mathrm{op}}$ bounded, and $Z$ having independent entries, with mean $0$, variance $1$, and $4+\varepsilon$-th bounded moments.
```

> [!notation]
> - $Z$ — the matrix of independent centered entries of variance one.
> - $\varepsilon$ — a positive exponent such that moments of order $4+\varepsilon$ are bounded.

## Remarks

- The factor model does not require Gaussian entries; Gaussian data is the special case used in the source's numerical illustrations.
- The assumption is the data condition of Theorem 1 of [[wortsman2026random]]; the source evaluates the risk and the deterministic equivalent under it.
