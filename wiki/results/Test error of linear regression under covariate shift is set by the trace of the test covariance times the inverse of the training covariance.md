---
type: result
summary: The expected squared error of least squares under a Gaussian covariate shift is the noise variance times the trace of the test covariance in the inverse training covariance, divided by the excess sample count.
rigor: proved
kind: proposition
provenance: published
source: "[[tripuraneni2021covariate]]"
locator: "Prop. 3.1"
assumes: ["[[Gaussian covariates with a training and a test covariance]]", "[[Linear model with additive noise]]", "[[Gaussian label noise]]", "[[Linear regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[More samples than parameters]]"]
independent-of: [initialization]
quantity: ["[[Risk under a covariate shift]]"]
about: ["[[Distribution shift]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the training inputs be [[Gaussian covariates with a training and a test covariance|Gaussian with covariance $\Sigma$]] and the test inputs Gaussian with covariance $\Sigma_{\mathrm{test}}$, and let the labels follow a [[linear model with additive noise|linear model with a fixed coefficient vector]] and have [[Gaussian label noise|Gaussian noise]]. Fit [[Linear regression (definition)|linear regression]] by least squares, so that the fitted coefficients are the [[Exact minimizer of the training objective|exact minimizer of the squared error]]. For every input dimension $d$ and every sample size $n > d + 1$, the [[risk under a covariate shift|expected squared error on a test input]] is

$$R_{\mathrm{test}} = \frac{\sigma^2}{n - d - 1} \operatorname{tr}\left( \Sigma_{\mathrm{test}} \Sigma^{-1} \right),$$

where $\sigma^2$ is the variance of the label noise and the expectation is over the training sample and the test input. The test point carries no noise of its own.

```quote
For fixed dimension $n_{0}$ and sample size $m\!>\!n_{0}\!+\!1$, the test error of LR is given by

$\displaystyle E_{\Sigma^{*}}^{\text{LR}}=\sigma_{\varepsilon}^{2}\frac{n_{0}}{m-n_{0}-1}\bar{\mathrm{tr}}(\Sigma^{*}\Sigma^{-1})=\sigma_{\varepsilon}^{2}\frac{n_{0}}{m-n_{0}-1}\frac{1}{n_{0}}\sum_{i=1}^{n_{0}}\frac{r_{i}}{\lambda_{i}}.$
```

## Proof

In the source, Proposition 3.1 of Section 3. The risk of least squares given the training inputs is $\sigma^2 \operatorname{tr}\left( \Sigma_{\mathrm{test}} (X^\top X)^{-1} \right)$; taking the expectation over the design, whose inverse sample covariance has mean $\Sigma^{-1}/(n-d-1)$, gives the formula.

## Remarks

- The source states it in Section 3 with the sample size written `m`, the input dimension `n_0`, the test covariance `Σ*` and the noise variance `σ_ε^2`, and writes the trace per dimension as `tr̄`.
- The source's Appendix D.1 states that although the main text assumes an isotropic prior on the coefficient vector, no generative assumption on it is needed for this result; that is why the target does not appear in the formula.
- The risk contains no trace of the target: least squares is unbiased when $n > d$, so all of the error is variance.
- The covariate shift enters through the single factor $\operatorname{tr}(\Sigma_{\mathrm{test}} \Sigma^{-1})$, which measures how much variance the test distribution puts into the directions that the training covariance has already made cheap to estimate. It is $d$ when the two covariances are equal, and the formula is then the usual risk $\sigma^2 d/(n-d-1)$ of least squares.
- The formula is for the underparameterized case, $n > d + 1$. With more parameters than samples the least-squares fit is not unique, and the source treats the overparameterized case for the random features model instead.