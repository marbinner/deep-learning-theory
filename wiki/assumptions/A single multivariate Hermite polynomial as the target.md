---
type: assumption
summary: "The target is one normalized Hermite polynomial of the whitened principal components of the input, without label noise."
axis: target
source: "[[karkada2026predicting]]"
locator: "Section 6 and Appendix D.1"
uses: ["[[Hermite eigensystem]]"]
review: draft
---

The target is one member of the [[Hermite eigensystem]] of the input covariance: $f^\star = h_\alpha$ for one multi-index $\alpha$. It is a product of one-dimensional Hermite polynomials of the principal components of the input, each component rescaled to unit variance. The labels are $y = f^\star(x)$, without noise.

```quote
Multi-Hermite targets. A single (normalized) multi-Hermite polynomials of the PCA components (Equation 3).
```

> [!notation]
> - $h_\alpha$ — the product of normalized Hermite polynomials of the principal components, with degree $\alpha_i$ in the $i$-th, as in [[Hermite eigensystem]].
> - $\alpha$ — the multi-index of the target.

## Remarks

- A run with this target has one component to learn. Comparing the learning times of many such runs is not the same as following many components within one run, where they share the network and can interfere.
