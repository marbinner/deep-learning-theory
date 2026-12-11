---
type: definition
kind: quantity
summary: "The expected squared error of a linear predictor on a new pair, minus the noise level: the squared distance of the fitted coefficient vector from the truth, in the covariance of the inputs."
source: "[[dohmatob2024model]]"
locator: "Section 3, Eq. (3); Section 3.1 of [[gerstgrasser2024model]]"
about: "[[Model collapse]]"
review: draft
---

Let the inputs $x$ be drawn from a distribution with mean zero and covariance $\Sigma$, let the labels be $y = x \cdot w^{\star} + \varepsilon$ with noise $\varepsilon$ of variance $\sigma^2$ independent of $x$, and let $\hat{w}$ be a coefficient vector fitted from a training sample. The **test error** of the predictor $x \mapsto x \cdot \hat{w}$ is its expected squared error on a new pair, minus the noise level,

$$E_{\mathrm{test}}(\hat{w}) = \mathbb{E}\left[(x_{\mathrm{test}}^{\top}\hat{w} - y_{\mathrm{test}})^{2}\right] - \sigma^{2} = \mathbb{E}\lVert \hat{w} - w^{\star} \rVert_{\Sigma}^{2} ,$$

the expectation over the training sample and the test pair $(x_{\mathrm{test}}, y_{\mathrm{test}})$ drawn from the true distribution independently of it.

> [!notation]
> - $E_{\mathrm{test}}$ — the test error of a predictor: its expected squared error on a new pair, minus the noise level.
> - $\varepsilon$ — the label noise of the linear model, with $\sigma^2$ its variance.

```quote
Thus, in classical linear regression, we are given a sample $(X,Y)\equiv\{(x_{1},y_{1}),\ldots,(x_{T},y_{T})\}$ of size $T$ from $P_{\Sigma,w_{0},\sigma^{2}}$ and we seek a linear model $\widehat{w}\in\mathbb{R}^{d}$ with small test error

$$E_{test}(\widehat{w}):=\mathbb{E}_{\widehat{w}}\,\mathbb{E}_{x,y}[(x^{\top}\widehat{w}-y)^{2}]-\sigma^{2}=\mathbb{E}_{\widehat{w}}\,[\|\widehat{w}-w_{0}\|_{\Sigma}^{2}]$$

where $(x,y)\sim P_{\Sigma,w_{0},\sigma^{2}}$ is a random clean test point.
```

## Remarks

- The identity holds for every linear estimator under squared loss: the expected squared error of the predictor minus the noise variance is the expected squared distance of the fitted vector from the truth, in the Mahalanobis norm of the input covariance. The sources of the recursive-regression results state it this way, [[dohmatob2024model]] in Section 3 and [[gerstgrasser2024model]] in Section 3.1.
- This is the squared test error of the ridge or least-squares predictor, not the generalization error of a predictive distribution; the two coincide for a linear predictor with Gaussian noise up to the noise level, which the subtraction removes.
- The quantity has no axis: it is measured in a setup, not a part of one.
