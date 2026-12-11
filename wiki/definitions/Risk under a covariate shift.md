---
type: definition
kind: quantity
summary: The expected squared error of a trained predictor, measured against the target function, on an input drawn from the test distribution rather than from the training distribution.
source: "[[tripuraneni2021covariate]]"
locator: "Section 2.1, Eq. (5)"
review: draft
---

Let a predictor $f$ be fitted on a training sample from a distribution of inputs with covariance $\Sigma$, and let the test inputs be drawn from a distribution with covariance $\Sigma_{\mathrm{test}}$ under which the conditional distribution of the label given the input is the same. The **risk under a covariate shift** is the expected squared error of $f$ on a fresh test input whose label is the value of the target function,

$$R_{\mathrm{test}}(f) = \mathbb{E}\left[ \left( f(x) - f^\star(x) \right)^2 \right],$$

where the expectation is over the test input, and over the training sample that $f$ was fitted on. The test point carries no label noise. The squared error splits into a squared bias and a variance.

```quote
Our central object of study is the expected test error for a datapoint $\mathbf{x}\sim\mathcal{N}(0,\Sigma^{*})$ where $\Sigma^{*}$ may be different from the training covariance $\Sigma$.
```

> [!notation]
> - $\Sigma_{\mathrm{test}}$ — the covariance of the test inputs.

## Remarks

- The difference from the [[out-of-sample prediction risk]] is where the new input comes from: there it is drawn from the distribution of the training inputs, here from the test distribution. The two agree when there is no shift.
- The source measures the error against the noiseless signal `β^T x/√n_0` and states that the expected test error is computed without label noise on the test point, so this is not the loss against a noisy test label.
- For squared loss the source writes the risk `E_{\Sigma^{*}}`, and writes the test covariance as `Σ*`.
- The quantity is defined for any predictor and any pair of input distributions, whatever the model; a result that computes it also fixes the model and the estimator.