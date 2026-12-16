---
type: result
kind: proposition
summary: "On an AR(1) Toeplitz covariance, in the population limit with vanishing ridge penalty the masked self-supervised ridge predictor beats PCA unless too many PCA directions are kept."
rigor: proved
provenance: published
source: "[[wortsman2026random]]"
locator: "Proposition 2"
assumes: ["[[Factor model with independent centered entries and bounded fourth moments]]", "[[Autoregressive Toeplitz covariance]]", "[[Masked self-supervised ridge predictor]]", "[[Ridge penalty vanishes in the population limit]]", "[[Number of PCA directions grows proportionally to dimension]]"]
independent-of: [target, architecture, initialization]
about: ["[[Masked prediction theory]]"]
review: draft
---

Let the data satisfy [[Factor model with independent centered entries and bounded fourth moments]] with the [[Autoregressive Toeplitz covariance]] $\Sigma_{jk} = \rho^{|j-k|}$ for a fixed $\rho \in (0,1)$. Let $\hat{A}$ be the [[Masked self-supervised ridge predictor]] and let $R_{\mathrm{SSR}}$ and $R_{\mathrm{PCA}}$ be the population generalization errors of $\hat{A}$ and of PCA with $q$ directions on new inputs, as in [[wortsman2026random]]. Under [[Ridge penalty vanishes in the population limit]] and [[Number of PCA directions grows proportionally to dimension]], with $\gamma = q/d$, we have

$$R_{\mathrm{PCA}} < R_{\mathrm{SSR}}$$

if and only if

$$\frac{2}{\pi}\arctan\!\left(\frac{1-\rho}{1+\rho}\tan\!\left(\frac{\pi}{2}\left(\frac{(2\rho)^2}{(1+\rho)^2+(1-\rho)^2}\right)\right)\right) \le \gamma .$$

The source writes the number of PCA directions as code `p` and the generalization errors as code `L(SSR)` and code `L(PCA_p)`.

```quote
#### Proposition 2 .

Consider centered data with distribution satisfying the assumptions of Theorem 1, and covariance of the form in Equation 4.5, with a fixed parameter $\rho\in(0,1)$. Let $L(\mathrm{SSR})$ and $L(\mathrm{PCA}_{p})$ denote the population limit of the generalization error for self-supervised ridge regression and PCA with $p$ directions, respectively. Let $\gamma:=\frac{p}{d}$. Then, as $d$ grows to infinity and $\lambda\to 0^{+}$, we have

$$L(\mathrm{PCA}_{p})<L(\mathrm{SSR}),$$

(4.6)

if and only if

$$\dfrac{2}{\pi}\arctan\left(\frac{1-\rho}{1+\rho}\tan\left(\frac{\pi}{2}\left(\dfrac{(2\rho)^{2}}{(1+\rho)^{2}+(1-\rho)^{2}}\right)\right)\right)\leq\gamma.$$
```

> [!notation]
> - $\rho$ — the autoregressive correlation parameter in $(0,1)$.
> - $\gamma$ — the fraction of the dimension used as the number of PCA directions, $\gamma = q/d$.
> - $q$ — the number of PCA directions; the source writes `p`.
> - $R_{\mathrm{SSR}}$ — the population generalization error of the masked self-supervised ridge predictor; the source writes `L(\mathrm{SSR})`.
> - $R_{\mathrm{PCA}}$ — the population generalization error of PCA with $q$ directions; the source writes `L(\mathrm{PCA}_{p})`.

## Proof

The source proves the comparison in Appendix D.4 of [[wortsman2026random]] by evaluating the population generalization errors of the masked predictor and PCA for the Toeplitz covariance, using the spectral properties of the AR(1) covariance and its degrees of freedom.

## Remarks

- The left-hand side of the inequality increases with $\rho$: the stronger the correlation between neighboring coordinates, the larger the fraction $\gamma$ of coordinates PCA must keep to match the masked predictor, so in the population limit the number of PCA directions needed is extensive in the dimension.
- The comparison is in the infinite-data population limit with vanishing ridge penalty; the source also compares the two methods at finite sample size numerically (Figure 5 of [[wortsman2026random]]).
- On the spiked covariance model the ordering is reversed: there PCA has strictly smaller error than the masked predictor for every number of directions ([[PCA outperforms masked self-supervised ridge regression on a spiked covariance]]).
