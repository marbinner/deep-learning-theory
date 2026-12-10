---
type: definition
kind: object
summary: Fitting a positive semidefinite matrix to a subset of its entries through a factor, with a penalty on large rows of the factor.
axis: [architecture, objective]
source: "[[ge2016matrix]]"
locator: "Section 5, Eq. (5.1)"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

**Matrix completion** recovers a symmetric positive semidefinite matrix $Z^\star \in \mathbb{R}^{D \times D}$ of rank at most $r$ from a subset $\mathcal{I}$ of its entries, by fitting a factor $U \in \mathbb{R}^{D \times r}$ and the matrix $Z = U U^\top$ to the observed entries. As in [[Matrix factorization regression]], the fit is on the factor, and the objective of the source is

$$f(U) = \frac{1}{2} \lVert P_{\mathcal{I}}(Z^\star - U U^\top) \rVert_{\mathrm{F}}^2 + \lambda \Psi(U), \qquad \Psi(U) = \sum_{i=1}^{D} h(\lVert U_i \rVert),$$

where $P_{\mathcal{I}}$ keeps the entries in $\mathcal{I}$ and sets the others to zero, $h(t) = (|t| - \alpha)^4 \mathbf{1}\{t \ge \alpha\}$, and $\alpha > 0$ is a threshold. The penalty $\Psi$ vanishes for a factor whose rows are at most $\alpha$ long and grows as the fourth power of the excess.

```quote
Recall that in this case we assume the original matrix $M=ZZ^{T}$, where $Z\in\mathbb{R}^{d\times r}$. We also assume Assumption 1. The objective function is very similar to the rank 1 case $$f(X)=\frac{1}{2}\left\lVert P_{\Omega}(M-XX^{\top})\right\rVert_{F}^{2}+\lambda R(X)\,,$$ (5.1) where $R(X)=\sum_{i=1}^{d}r(\|X_{i}\|)\,.$ Recall that $r(t)=(|t|-\alpha)^{4}\Ind_{t\geqslant\alpha}$.
```

> [!notation]
> - $Z^\star$ — the positive semidefinite target matrix of rank at most $r$.
> - $\mathcal{I}$ — the set of observed entries of the target.
> - $P_{\mathcal{I}}$ — the operator that keeps the entries in $\mathcal{I}$ and sets the others to zero.
> - $\Psi$ — the penalty on the factor, the sum of $h$ over its rows.
> - $h$ — the penalty on one row of the factor, $(|t| - \alpha)^4$ above the threshold $\alpha$.
> - $\alpha$ — the row norm above which the penalty applies.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source writes `X` for the factor and `M` for the target; this note writes $U$ and $Z^\star$, as [[Matrix factorization regression]] does, and writes `P_\Omega` as $P_{\mathcal{I}}$ because $\Omega$ is the wiki's symbol for orders of growth.
- The source's symbol for the penalty is `R`; this note writes $\Psi$, because $R$ is the wiki's symbol for the risk.
- The penalty is not part of the usual matrix completion objective: the source adds it so that the analysis can rule out local minima whose factor has a very long row, and it vanishes on the factors that the theorem concludes are the only local minima.
- The source also writes the penalty of the rank-one case with the letter `r` for the function of one coordinate; this note writes $h$, because $r$ is the number of columns of the factor.
