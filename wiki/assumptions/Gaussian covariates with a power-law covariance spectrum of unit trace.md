---
type: assumption
summary: "The inputs are centred Gaussian, the eigenvalues of their covariance fall as a power of the rank with an exponent above one, and the eigenvalues add up to one."
axis: data
source: "[[braun2025fast]]"
locator: "Section 2"
implies: ["[[Centred Gaussian inputs with any positive definite covariance]]"]
review: draft
---

The inputs are independent draws $x \sim \mathcal{N}(0, \Sigma)$, where the eigenvalues of $\Sigma$ are

$$\gamma_i = \frac{i^{-a}}{\sum_{j=1}^d j^{-a}}, \qquad i = 1, \dots, d, \qquad a > 1,$$

so that $\operatorname{tr}(\Sigma) = 1$.

```quote
We assume a power-law spectrum, $$\lambda_{i}\;=\;\frac{i^{-a}}{\sum_{j=1}^{d}j^{-a}},\qquad a>1,$$ so that $\mathrm{tr}(Q)=1$. This assumption reflects the slow, heavy-tailed eigenvalue decay observed in many empirical covariance spectra (e.g., images, text embeddings, kernel features).
```

> [!notation]
> - $\gamma_i$ — the $i$-th largest eigenvalue of the input covariance; the source writes it `λ_i`.
> - $a$ — the exponent with which the eigenvalues fall.

## Remarks

- For $a > 1$ the first few directions carry a fixed share of the variance, whatever the dimension. The smallest eigenvalue is of order $d^{-a}$.
