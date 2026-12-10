---
type: assumption
summary: The training and test input distributions have the same average variance, so that a covariate shift changes the shape of the spectrum but not its overall scale.
axis: data
source: "[[tripuraneni2021covariate]]"
locator: "Assumption 4"
review: draft
---

The average eigenvalue of the training covariance equals that of the test covariance,

$$\frac{\operatorname{tr} \Sigma}{d} = \frac{\operatorname{tr} \Sigma_{\mathrm{test}}}{d} .$$

```quote
This observation motivates the following assumption: [...] The training and test covariance scales are equal, $\mathbb{E}_{\mu}[\lambda]=\mathbb{E}_{\mu}[r]$, i.e. $s=s_{*}$.
```

> [!notation]
> - $\Sigma_{\mathrm{test}}$ — the covariance of the test inputs.

## Remarks

- The condition is what standardization of the inputs, or a normalization layer, is usually taken to achieve, as the source notes after stating it.
- Under it, the order of [[Easier and harder covariate shifts]] compares shifts that restructure the covariances without changing their scale, and the source's results become independent of the constants of the activation that would otherwise enter.
- Without it, the scale mismatch also changes the bias of the model, and the source's conditions for the ordering of the test error become conditions on those constants.