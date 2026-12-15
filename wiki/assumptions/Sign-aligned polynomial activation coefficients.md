---
type: assumption
summary: The Hermite coefficients of the activation agree in sign with those of the polynomial link over the link's degrees.
axis: architecture
source: "[[lee2024neural]]"
locator: "Assumption 3"
review: draft
---

Let the link be the polynomial $g(z) = \sum_{i=\kappa}^{D} \alpha_i \mathrm{He}_i(z)$ and let the activation of unit $j$ be the polynomial $\varphi_j(z) = \sum_{i=0}^{C_\varphi} \beta_{j,i}\mathrm{He}_i(z)$, in the Hermite basis of the standard Gaussian measure. The coefficients satisfy

$$\alpha_i \beta_{j,i} \ge 0 \qquad \text{for every } i \text{ with } \kappa \le i \le D .$$

```quote
Given the Hermite expansions $\sigma_{*}(z)=\sum_{i=p}^{q}\alpha_{i}\mathsf{He}_{i}(z)$, $\sigma_{j}(z)=\sum_{i=0}^{C_{\sigma}}\beta_{j,i}\mathsf{He}_{i}(z)$, we assume the coefficients satisfy $\alpha_{i}\beta_{j,i}\geq 0$ for $p\leq i\leq q$.
```

> [!notation]
> - $g$ — the polynomial link function of the target, written `\sigma_*` in the source.
> - $z$ — a standard normal variable.
> - $C_\varphi$ — the degree of the activation, written `C_\sigma` in the source.
> - $\alpha_i$ — the $i$-th Hermite coefficient of the link.
> - $\beta_{j,i}$ — the $i$-th Hermite coefficient of the activation of unit $j$.
> - $\kappa$, $D$ — the first and last Hermite degree of the link, written `p` and `q` in the source.
> - $\mathrm{He}_i$ — the $i$-th Hermite polynomial.

## Remarks

- The source writes the link as `\sigma_*` and the activation as `\sigma_j`; this note writes $g$ and $\varphi_j$ in the wiki's notation, and its body does not use $\sigma$ for either.
- The source notes that the condition holds in the well-specified case where the activation equals the link, and that random signs for the coefficients of the activation make a constant fraction of units satisfy it for any polynomial link (Lemma 4 of the source).
