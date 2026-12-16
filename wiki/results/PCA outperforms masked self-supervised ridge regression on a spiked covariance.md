---
type: result
kind: lemma
summary: "For centered data from a single-spike covariance model, in the infinite-data limit PCA with any number of directions has strictly smaller generalization error than masked self-supervised ridge regression."
rigor: proved
provenance: published
source: "[[wortsman2026random]]"
locator: "Lemma 4.1"
assumes: ["[[Spiked covariance model (definition)]]", "[[Masked self-supervised ridge predictor]]", "[[Infinite-data generalization error]]"]
independent-of: [target, architecture, initialization]
about: ["[[Masked prediction theory]]"]
review: draft
---

Let the inputs follow the single-spike [[Spiked covariance model (definition)]] with covariance $\Sigma = I_d + (\rho-1)u u^\top$, spike strength $\rho \ge 1$ and unit spike direction $u$ (the source writes the spike strength as `theta >= 0` and the unit direction as `v` in the sphere `S^{d-1}`). Let $\hat{A}$ be the [[Masked self-supervised ridge predictor]], and let $R_{\mathrm{SSR}}$ and $R_{\mathrm{PCA}}$ be the infinite-data generalization errors of $\hat{A}$ and of PCA with $q \ge 1$ directions. Then, for any spike strength, any ridge penalty and any $q \ge 1$,

$$R_{\mathrm{PCA}} < R_{\mathrm{SSR}} .$$

```quote
#### Lemma 4.1 .

Consider centered data with distribution satisfying the assumptions of Theorem 1, and covariance $\Sigma=I_{d}+\theta vv^{\top}$, for $\theta\geq 0$ and $v\in\mathbb{S}^{d-1}$. Let $L(\mathrm{SSR})$ denote the infinite-data generalization error in eq. 2.3 for Self-Supervised Ridge Regression, and $L(\mathrm{PCA}_{p})$ denote the infinite-data generalization error for PCA with $p$ directions. Then, for any values of $\theta,\lambda$ and $p\geq 1$, we have:

$$L(\mathrm{PCA}_{p})<L(\mathrm{SSR}).$$
```

> [!notation]
> - $\rho$ — the population eigenvalue of the single spike, $\rho \ge 1$; the source writes $\theta = \rho - 1$.
> - $u$ — the unit spike direction; the source writes `v`.
> - $q$ — the number of PCA directions; the source writes `p`.
> - $R_{\mathrm{SSR}}$ — the infinite-data generalization error of masked self-supervised ridge regression.
> - $R_{\mathrm{PCA}}$ — the infinite-data generalization error of PCA with $q$ directions.

## Proof

The source proves the comparison in Appendix D.3 of [[wortsman2026random]] by computing the infinite-data generalization errors of the two procedures for the rank-one covariance and comparing them.

## Remarks

- On a spiked covariance the masked predictor does not recover the spike better than PCA: the source notes that for isotropic data the best zero-diagonal predictor is zero, and the spike introduces only weak coordinate correlations, so the approximation error of the masked predictor can be no better than that of predicting the mean.
- This is the counterpart to the autoregressive covariance case, where masked self-supervised ridge regression outperforms PCA unless the number of PCA directions is extensive in the dimension ([[Masked self-supervised ridge regression outperforms PCA on an autoregressive covariance]]).
- The lemma is an infinite-data statement; the source separately studies the spectrum of the masked predictor in the spiked model and finds a BBP-type transition at the same signal strength as the sample covariance (Proposition 1 of [[wortsman2026random]]).
