---
type: definition
kind: object
summary: The function that maps a predicted distribution to the conditional distribution of the label given that prediction.
source: "[[vaicenavicius2019evaluating]]"
locator: "Section 3.1, Eq. (4)"
review: draft
---

For a probabilistic classifier $g$ on $C$ classes, the **calibration function** $r \colon \Delta_{C-1} \to \Delta_{C-1}$ maps a predicted distribution to the distribution of the label among the inputs on which the classifier makes that prediction:

$$r(\mu) = \mathbb{P}\bigl(Y \in \cdot \mid g(X) = \mu\bigr),$$

for every $\mu \in \Delta_{C-1}$ at which the conditional distribution is defined. The classifier is [[Calibration of a probabilistic classifier|calibrated]] exactly when $r$ is the identity function on the predictions it makes.

```quote
By the definition of reliability in (1), a model is reliable if and only if its calibration function is the identity function. Furthermore, deviations from the identity function capture the degree of miscalibration present at different predictions.
```

> [!notation]
> - $r$ — the calibration function of a probabilistic classifier.

## Remarks

- The source calls $r$ the canonical calibration function, and calls the calibration function induced by a function of the label and the prediction a calibration lens.
- The function is a property of the classifier and the data distribution together: it says, for each predicted distribution, what the label actually does among the inputs that receive it.
- The source notes that with many classes there is usually too little data to estimate $r$ over the whole simplex, which is why it also evaluates restrictions of it, such as the one that keeps the predicted class and its probability.
