---
type: assumption
summary: The model is a two-layer fully connected network in the infinite-width kernel limit, with a feature covariance small enough for the integrals of the sensitivity analysis, and a quadratic approximation of the ReLU kernel profile.
axis: architecture
source: "[[herrmann2024foundations]]"
locator: "Section 6"
review: draft
---

The model of the theorems is a two-layer fully connected network whose first layer has a possibly nonlinear activation, in the limit of infinite width, so that learning it is approximated by regression with the [[Neural tangent kernel regression predictor (definition)]] of the architecture. Two further conditions make the integrals closed-form: the covariance matrix of the two-dimensional latent feature is small, written $s\,[1, \sigma_{12}; \sigma_{12}, 1]$ with the scale $s > 0$ taken small, and the profile $h$ of the ReLU kernel is replaced by the quadratic approximation $\widehat{h}(u) = \frac{815}{3072}(1 + u)^2$.

```quote
For tractability of the analysis, we consider a few simplifying assumptions. We focus on 2-layer fully connected architectures for which the kernel of the ReLU networks admits a simple closed form. In addition, to be able to compute integrations that arise in the analysis, we resort to an asymptotic approximation which assumes covariance matrix is small. [...] Finally, in order to handle the analysis for a ReLU kernel, we will use a polynomial approximation.
```

> [!notation]
> - $s$ — the scale of the covariance matrix of the two-dimensional latent feature; it is taken small.
> - $\sigma_{12}$ — the correlation between the two latent features in the two-dimensional space; the same as $\sigma_{\mathrm{sc}}$ of the generative framework.
> - $\widehat{h}$ — the quadratic approximation of the ReLU kernel profile $h$.

## Remarks

- The source checks that the approximations do not change the trend: in its Appendix I it compares the predictions of the quadratic approximation and of the exact ReLU kernel with a real covariance matrix and finds the same predictions.
- This is a condition on the model, not on the data: the data condition is [[Two Gaussian mixture features with independent amplification]], and the target condition is the binary label of the framework.
- [[A linear network is unbiased to feature availability]] and [[A one-hidden-layer ReLU network is biased toward the more available feature]] state their results under this condition.