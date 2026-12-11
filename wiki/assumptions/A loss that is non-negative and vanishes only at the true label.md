---
type: assumption
summary: The loss is non-negative on every pair of a prediction and a label, and is zero only when the prediction equals the label.
axis: objective
source: "[[ayed2023data]]"
locator: "Section 3.3, assumption (i)"
review: draft
---

The loss $\ell$ is non-negative, and it is zero if and only if the prediction equals the label. A loss with this property is a proper loss for the label: it cannot be made zero by predicting something other than the truth.

```quote
We further assume that:

- (i) the loss is non-negative and that $\ell(y,y^{\prime})=0$ if and only if $y=y^{\prime}$.
```

## Remarks

- The cross-entropy, the squared error, the absolute error and the exponential loss satisfy both of the source's assumptions. The hinge loss is the exception that [[ayed2023data]] names, but it fails their second assumption, that the loss has a unique increasing minimizer, and not the one on this page.
