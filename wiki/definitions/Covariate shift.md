---
type: definition
kind: object
summary: A distribution shift in which the training and test inputs have different distributions while the conditional distribution of the label given the input stays the same.
axis: [data, target]
source: "[[tripuraneni2021covariate]]"
locator: "Abstract and Section 1"
review: draft
---

A **covariate shift** is a difference between the distribution of the training inputs and the distribution of the inputs the model is tested on, under which the conditional distribution of the label given the input is the same for the two. The training inputs are drawn from a distribution with covariance $\Sigma$ and the test inputs from one with covariance $\Sigma_{\mathrm{test}}$, and the conditional distribution that generates the labels is common to both.

```quote
A significant obstacle in the development of robust machine learning models is covariate shift, a form of distribution shift that occurs when the input distributions of the training and test sets differ while the conditional label distributions remain the same.
```

> [!notation]
> - $\Sigma_{\mathrm{test}}$ — the covariance of the test inputs.

## Remarks

- The definition fixes the shape of the shift and not its cause: the two input distributions may differ in overall scale, in the spectrum of their covariances, or in the directions in which those covariances vary.
- It is a special case of a distribution shift. A shift in which the conditional distribution of the label given the input changes as well is not a covariate shift, and the results on this page do not cover it.
- The source writes the test covariance as `Σ*`.
- The shift is not a property of one dataset but a relation between two distributions, so a result that is about it names it in its text rather than assuming it: the results on this page hold for every pair of covariances, the equal pair included.