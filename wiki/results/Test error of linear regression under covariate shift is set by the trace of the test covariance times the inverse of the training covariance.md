---
type: result
summary: The expected squared error of least squares under a Gaussian covariate shift is the noise variance times the trace of the test covariance in the inverse training covariance, divided by the excess sample count.
rigor: proved
kind: proposition
provenance: published
source: "[[tripuraneni2021covariate]]"
locator: "Prop. 3.1"
assumes: ["[[Gaussian covariates with a training and a test covariance]]", "[[Linear model with additive noise]]", "[[Gaussian label noise]]", "[[Linear regression (definition)]]", "[[No explicit regularization]]", "[[Exact minimizer of the training objective]]", "[[More samples than parameters]]"]
independent-of: [initialization]
quantity: ["[[Risk under a covariate shift]]"]
about: ["[[Distribution shift]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the training inputs be [[Gaussian covariates with a training and a test covariance|Gaussian with covariance $\Sigma$]] and the test inputs Gaussian with covariance $\Sigma_{\mathrm{test}}$, and let the labels follow a [[linear model with additive noise|linear model with a fixed coefficient vector]] and have [[Gaussian label noise|Gaussian noise]]. Fit [[Linear regression (definition)|linear regression]] by least squares with [[No explicit regularization|no explicit regularization]], so that the fitted coefficients are the [[Exact minimizer of the training objective|exact minimizer of the squared error]]. For every input dimension $d$ and every sample size $n > d + 1$, the [[risk under a covariate shift|expected squared error on a test input]] is

$$R_{\mathrm{test}} = \frac{\sigma^2}{n - d - 1} \operatorname{tr}\left( \Sigma_{\mathrm{test}} \Sigma^{-1} \right),$$

where $\sigma^2$ is the variance of the label noise and the expectation is over the training sample and the test input. The test point carries no noise of its own.

```quote
For fixed dimension $n_{0}$ and sample size $m\!>\!n_{0}\!+\!1$, the test error of LR is given by

$\displaystyle E_{\Sigma^{*}}^{\text{LR}}=\sigma_{\varepsilon}^{2}\frac{n_{0}}{m-n_{0}-1}\bar{\mathrm{tr}}(\Sigma^{*}\Sigma^{-1})=\sigma_{\varepsilon}^{2}\frac{n_{0}}{m-n_{0}-1}\frac{1}{n_{0}}\sum_{i=1}^{n_{0}}\frac{r_{i}}{\lambda_{i}}.$
```

```figure
id: linear-regression-covariate-shift-risk
title: Expected squared error *R*test of least squares against sample size *n*
about: The test error of ridgeless linear regression under a Gaussian covariate shift, Proposition 3.1 (Eq. 14) of Tripuraneni, Adlam and Pennington, Covariate Shift in High-Dimensional Random Feature Regression (arXiv:2111.08234): R_test = σ² tr(Σ_test Σ⁻¹) / (n − d − 1) for n > d + 1. The blue curve is the formula at the chosen trace factor, and the grey curve is the unshifted risk σ² d / (n − d − 1) that the statement's Remarks give when the test covariance equals the training covariance. Drawn for sample size n from 0 to 30, input dimension d from 1 to 10, noise variance σ² from 0.1 to 2 and trace factor from 1 to 20.
x: sample size *n* | 0 .. 30
y: expected squared error *R*test | 0 .. 4
control: d | input dimension *d* | 1 .. 10 step 1 | 4
control: sigma | noise variance *σ*² | 0.1 .. 2 step 0.1 | 0.5
control: trace | trace factor tr(Σtest Σ⁻¹) | 1 .. 20 step 1 | 8
series: test error | if(x > d + 1, sigma * trace / (x - d - 1), nan)
series: no shift | if(x > d + 1, sigma * d / (x - d - 1), nan) | grey
rule: x = d + 1 | threshold *n* = *d* + 1
```

## Proof

In the source, Proposition 3.1 of Section 3. The risk of least squares given the training inputs is $\sigma^2 \operatorname{tr}\left( \Sigma_{\mathrm{test}} (X^\top X)^{-1} \right)$; taking the expectation over the design, whose inverse sample covariance has mean $\Sigma^{-1}/(n-d-1)$, gives the formula.

## Remarks

- The source states it in Section 3 with the sample size written `m`, the input dimension `n_0`, the test covariance `Σ*` and the noise variance `σ_ε^2`, and writes the trace per dimension as `tr̄`.
- The source's Appendix D.1 states that although the main text assumes an isotropic prior on the coefficient vector, no generative assumption on it is needed for this result; that is why the target does not appear in the formula.
- The risk contains no trace of the target: least squares is unbiased when $n > d$, so all of the error is variance.
- The covariate shift enters through the single factor $\operatorname{tr}(\Sigma_{\mathrm{test}} \Sigma^{-1})$, which weights the variance the test distribution puts into each eigendirection of the training covariance by the inverse of the corresponding training eigenvalue, so directions the training data determine badly (with small eigenvalue) count most. It is $d$ when the two covariances are equal, and the formula is then the usual risk $\sigma^2 d/(n-d-1)$ of least squares.
- The formula is for the underparameterized case, $n > d + 1$. With more parameters than samples the least-squares minimizers are not unique; the source takes the minimum-norm interpolant and recovers its error as the ridgeless limit of the random features model in Appendix D.2.2, in the overparameterized case.