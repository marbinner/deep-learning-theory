---
type: assumption
summary: The training inputs are Gaussian with one covariance and the test inputs are Gaussian with another, both positive definite.
axis: data
source: "[[tripuraneni2021covariate]]"
locator: "Section 2.1"
review: draft
---

The training inputs $x_1, \dots, x_n \in \mathbb{R}^d$ are independent draws from $\mathcal{N}(0, \Sigma)$ and the test inputs are independent draws from $\mathcal{N}(0, \Sigma_{\mathrm{test}})$, where $\Sigma$ and $\Sigma_{\mathrm{test}}$ are positive definite covariance matrices. The two covariances may be equal, which is the case of no shift, or different in spectrum or in scale.

```quote
we consider the task of learning an unknown function from $m$ i.i.d. samples $(\mathbf{x}_{i},y_{i})\in\mathbb{R}^{n_{0}}\times\mathbb{R}$ for $i\in\{{1,\ldots,m}\}$, where the covariates are Gaussian, $\mathbf{x}_{i}\sim\mathcal{N}(0,\Sigma)$ with positive definite covariance matrix $\Sigma$ [...] Our central object of study is the expected test error for a datapoint $\mathbf{x}\sim\mathcal{N}(0,\Sigma^{*})$ where $\Sigma^{*}$ may be different from the training covariance $\Sigma$.
```

> [!notation]
> - $\Sigma_{\mathrm{test}}$ — the covariance of the test inputs.

## Remarks

- The condition fixes the shape of the two input distributions and says nothing about the labels: a result that also fixes the labels assumes something on the target, such as [[Isotropic Gaussian target coefficients]].
- The source writes the training sample size as `m`, the input dimension as `n_0`, and the test covariance as `Σ*`.
- The condition is more specific than a sub-Gaussian design, because the exact asymptotic results that cite it use the Gaussian law and not only its moments.