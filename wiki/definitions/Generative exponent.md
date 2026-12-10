---
type: definition
kind: quantity
summary: "The first degree at which a conditional Hermite moment of the projection given the label is non-zero, which sets the sample complexity of a Gaussian single-index model."
source: "[[damian2024computational]]"
locator: "Definition 2.4"
review: draft
---

The **generative exponent** $k^\star$ of the joint law $\mathcal{P}$ of the projection and the label in a [[Gaussian single-index model (definition)|Gaussian single-index model]] is the smallest $k \ge 1$ for which $\nu_k \ne 0$. Here

$$\zeta_k(y) = \mathbb{E}[h_k(z) \mid y], \qquad \nu_k = \lVert \zeta_k \rVert,$$

$\zeta_k$ is the conditional $k$-th Hermite moment of the projection given the label, $h_k$ is the normalized Hermite polynomial of degree $k$, and the norm is taken under the distribution of the label.

```quote
Therefore when $\mathsf{P}$ is not a product measure, as is required by Definition 1.1, we have that $I_{\chi^{2}}[\mathsf{P}]>0$ so there exists $k\geq 1$ such that $\lambda_{k}\neq 0$. We define the generative exponent ${k^{\star}}$ as the first such $k$: $\displaystyle{k^{\star}}(\mathsf{P}):=\min\{k\geq 1;\lambda_{k}\neq 0\}\quad\mbox{where}\quad\lambda_{k}:=\left\|\zeta_{k}\right\|_{\mathsf{P}_{y}}\quad\mbox{and}\quad\zeta_{k}:=\mathbb{E}_{\mathsf{P}}[h_{k}(Z)|Y].$
```

> [!notation]
> - $k^\star$ — the generative exponent of a single-index model: the first degree at which a conditional Hermite moment is non-zero.
> - $\zeta_k$ — the conditional $k$-th Hermite moment of the projection given the label.
> - $\nu_k$ — the norm of $\zeta_k$ under the distribution of the label.
> - $h_k$ — the normalized Hermite polynomial of degree $k$.

## Remarks

- The source writes the exponent as `k^*`, the conditional moment as `ζ_k` and its norm as `λ_k`; this note writes $k^\star$ and $\nu_k$, because the star is written above the line in this wiki's notation and $\lambda$ is the strength of a penalty.
- The norm $\nu_k$ depends on the law of $(z,y)$ only, not on the direction $w^\star$.
- The source calls the analogous exponent of the conditional mean $\mathbb{E}[y \mid z]$ the *information exponent*; the generative exponent is at most it, because $\nu_k = 0$ implies that the $k$-th coefficient of the conditional mean vanishes (Section 2).
- The source shows that the exponent is the smallest information exponent over all transformations of the label (Proposition 2.6), and constructs, for every $k$, a smooth link function whose model has generative exponent $k$ (Theorem 5.1).
