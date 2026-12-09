---
type: result
summary: Every interpolating solution pays at least of order n/m in test error, and for Gaussian features the ideal interpolator attains that order.
rigor: proved
kind: theorem
provenance: published
source: "[[muthukumar2020harmless]]"
locator: "Theorem 1 and Corollaries 1 and 2"
assumes: ["[[Linear model with additive noise]]", "[[Gaussian label noise]]", "[[Isotropic Gaussian covariates]]", "[[More parameters than samples]]", "[[Linear regression (definition)]]", "[[No explicit regularization]]", "[[Exact minimizer of the training objective]]"]
independent-of: [initialization]
quantity: ["[[Out-of-sample prediction risk]]"]
explains: ["[[Benign overfitting]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume the [[linear model with additive noise]] with [[Gaussian label noise]], $m$ features, $m > n$, so that there are [[more parameters than samples]], [[isotropic Gaussian covariates]] and a training matrix $X$ of rank $n$. Let $\hat\theta$ be any estimator that interpolates the training labels, $X\hat\theta = y$, and let $R_X(\hat\theta;\theta^\star)$ be its [[out-of-sample prediction risk]]. For every $\omega \in (0,1)$, with probability at least $1 - \exp(-n/2) - \exp(-\omega^2 n/8)$,

$$R_X(\hat\theta;\theta^\star) \ge \frac{n(1-\omega)}{(\sqrt{m}+2\sqrt{n})^2}\,\sigma^2 .$$

The ideal interpolator, the interpolating solution with the smallest risk, satisfies, with probability at least $1 - \exp(-n/2) - \exp(-\omega^2 n/8)$,

$$R_X(\hat\theta;\theta^\star) \le \frac{n(1+\omega)}{(\sqrt{m}-2\sqrt{n})^2}\,\sigma^2 .$$

Consequently, when $m/n \to \infty$, the fundamental price of interpolation is of order $\sigma^2 n/m$, and it vanishes.

> [!notation]
> - $\omega$ — the parameter of the probability bound.

```quote
Corollary 1. For any $0<\delta<1$, the fundamental price of any interpolating solution is at least: [...] 3. $\displaystyle\mathcal{E}_{\mathsf{test}}^{*}\geq\left(\frac{n(1-\delta)}{(\sqrt{d}+2\sqrt{n})^{2}}+1\right)\sigma^{2}=\omega\left(\frac{\sigma^{2}n}{d}\right)$ (5) with probability greater than or equal to $(1-e^{-n/2}-e^{-n\delta^{2}/8})$ for any Gaussian feature family, i.e. any feature family satisfying the Gaussian Assumption 3.

[...]

Corollary 2. For any $0<\delta<1$ and: 1. Random whitened feature matrix $\mathbf{B}_{\mathsf{train}}$ satisfying the Gaussian Assumption 3, the fundamental price of interpolation is at most $\displaystyle\mathcal{E}_{\mathsf{test}}^{*}\leq\left(\frac{n(1+\delta)}{(\sqrt{d}-2\sqrt{n})^{2}}+1\right)\sigma^{2}=\mathcal{O}\left(\frac{\sigma^{2}n}{d}\right)$ (6) with probability greater than or equal to $(1-e^{-n/2}-e^{-n\delta^{2}/8})$.
```

## Proof

In [[muthukumar2020harmless]], Theorem 1 gives the exact risk of the ideal interpolator. The lower bound is Equations (9) and (10), using the singular-value bound of Lemma 1; the upper bound is Equations (11) and (12). Both are proved in Section 3.3 for Gaussian features.

## Remarks

- The source writes `d` for the number of features; this note writes $m$.
- The noise is Gaussian in the source (Section 2), and the probabilities of the bounds are for that noise. The predictor is linear, and an estimator that fits the training labels exactly is an [[exact minimizer of the training objective]] of [[Linear regression (definition)|linear regression]] with [[no explicit regularization]]: the bounds are about such estimators however they are computed, so nothing is initialized.
- The lower bound holds for every interpolating solution; the upper bound is for the ideal interpolator, which is a benchmark that depends on the true coefficient vector and need not be computable from the data.
- The source's Corollaries 1 and 2 display an additional additive $\sigma^2$; the inequalities above are the bounds (9)–(12) from which the source draws its conclusion that the price scales as $\sigma^2 n/m$.
