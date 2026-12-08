---
type: result
summary: Every interpolating solution pays at least of order n/m in test error, and for Gaussian features the ideal interpolator attains that order.
rigor: proved
kind: theorem
provenance: published
source: "[[muthukumar2020harmless]]"
locator: "Theorem 1 and Corollaries 1 and 2"
assumes: ["[[Linear model with additive noise]]", "[[Isotropic Gaussian covariates]]"]
uses: ["[[Out-of-sample prediction risk]]"]
explains: ["[[Benign overfitting]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume the [[linear model with additive noise]] with $m$ features, $m > n$, [[isotropic Gaussian covariates]] and a training matrix $X$ of rank $n$. Let $\hat\theta$ be any estimator that interpolates the training labels, $X\hat\theta = y$, and let $R_X(\hat\theta;\theta^\star)$ be its [[out-of-sample prediction risk]]. For every $\omega \in (0,1)$, with probability at least $1 - \exp(-n/2) - \exp(-\omega^2 n/8)$,

$$R_X(\hat\theta;\theta^\star) \ge \frac{n(1-\omega)}{(\sqrt{m}+2\sqrt{n})^2}\,\sigma^2 .$$

The ideal interpolator, the interpolating solution with the smallest risk, satisfies, with probability at least $1 - \exp(-n/2) - \exp(-\omega^2 n/8)$,

$$R_X(\hat\theta;\theta^\star) \le \frac{n(1+\omega)}{(\sqrt{m}-2\sqrt{n})^2}\,\sigma^2 .$$

Consequently, when $m/n \to \infty$, the fundamental price of interpolation is of order $\sigma^2 n/m$, and it vanishes.

> [!notation]
> - $\hat\theta$ — an estimator of the coefficient vector.
> - $\omega$ — the parameter of the probability bound.

## Proof

In [[muthukumar2020harmless]], Theorem 1 gives the exact risk of the ideal interpolator. The lower bound is Equations (9) and (10), using the singular-value bound of Lemma 1; the upper bound is Equations (11) and (12). Both are proved in Section 3.3 for Gaussian features.

## Remarks

- The source writes `d` for the number of features; this note writes $m$.
- The lower bound holds for every interpolating solution; the upper bound is for the ideal interpolator, which is a benchmark that depends on the true coefficient vector and need not be computable from the data.
- The source's Corollaries 1 and 2 display an additional additive $\sigma^2$; the inequalities above are the bounds (9)–(12) from which the source draws its conclusion that the price scales as $\sigma^2 n/m$.
