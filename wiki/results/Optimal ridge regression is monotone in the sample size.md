---
type: result
summary: With isotropic Gaussian inputs and a linear target, ridge regression with the optimal penalty never gets worse in expectation when a training sample is added.
rigor: proved
kind: theorem
provenance: published
source: "[[nakkiran2021optimal]]"
locator: "Theorem 1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Linear model with additive noise]]", "[[Linear regression (definition)]]", "[[Optimally tuned ridge penalty]]", "[[Exact minimizer of the training objective]]"]
independent-of: [initialization, regime]
excludes: ["[[Double descent]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the inputs be [[isotropic Gaussian covariates]] in $\mathbb{R}^d$ and let the labels follow a [[linear model with additive noise]] in which the noise is Gaussian with variance $\sigma^2$. For an estimator $\hat\beta_n$ computed from $n$ samples, let $\bar R(\hat\beta_n)$ be its expected test risk: the mean squared error on a new sample, averaged over the draw of the training set. Let $\hat\beta_n^{\mathrm{opt}}$ be the ridge estimator of [[Linear regression (definition)|linear regression]], the [[Exact minimizer of the training objective|exact minimizer]] of the penalized squared error, with the [[optimally tuned ridge penalty]]: the penalty $\lambda \ge 0$ that minimizes $\bar R$ for that $n$. Then for every dimension $d$, every $n$, every $\sigma > 0$ and every coefficient vector $\beta$,

$$\bar R\left(\hat\beta_{n+1}^{\mathrm{opt}}\right) \le \bar R\left(\hat\beta_n^{\mathrm{opt}}\right).$$

```quote
Theorem 1. In the setting above, the expected test risk of optimally-regularized well-specified isotropic linear regression is monotonic in samples. That is, for all $\beta^{*}\in\mathbb{R}^{d}$ and all $d\in\mathbb{N},n\in\mathbb{N},\sigma>0$,

$$\overline{R}(\hat{\beta}^{\textup{opt}}_{n+1})\leq\overline{R}(\hat{\beta}^{\textup{opt}}_{n})$$
```

## Proof

In the source, by writing the expected risk as an expectation over the singular values of the data matrix, coupling the data matrices with $n$ and $n + 1$ samples, and comparing their singular values through interlacing.

## Remarks

- The statement is not asymptotic: it holds for every finite $n$ and $d$, and for every fixed $\beta$ without averaging over a prior.
- Theorem 2 of the source shows that a penalty larger than optimal is also safe. With the ridge objective written as $\lVert X\beta - y \rVert^2 + \lambda \lVert \beta \rVert^2$, the expected risk is monotone in $n$ for every fixed $\lambda \ge d \sigma^2 / \lVert \beta \rVert^2$.
