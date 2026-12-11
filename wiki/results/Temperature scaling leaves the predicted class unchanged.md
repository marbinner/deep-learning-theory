---
type: result
summary: Dividing the logits of a trained classifier by a positive temperature never changes its predicted class.
rigor: proved
kind: corollary
provenance: published
source: "[[guo2017calibration]]"
locator: "Section 4.2"
assumes: ["[[Temperature scaling]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
about: ["[[Calibration]]"]
review: draft
---

For any input and any temperature $T > 0$, the class that [[Temperature scaling]] predicts is the class that the classifier it rescales predicts. The rescaled distribution changes the probabilities, and with them the calibration, but not the predicted class or the accuracy.

```quote
Because the parameter $T$ does not change the maximum of the softmax function, the class prediction $\hat{y}_{i}^{\prime}$ remains unchanged. In other words, temperature scaling does not affect the model's accuracy.
```

## Proof

The softmax is strictly increasing in each of its arguments: if $z_k > z_j$ then $\exp(z_k/T) > \exp(z_j/T)$ for every $T > 0$, and dividing by the same normalizing constant preserves the order. Hence the largest entry of $z(x)/T$ is the largest entry of $z(x)$, and the predicted class, which is the index of the largest entry, is unchanged.

## Remarks

- The statement is about the transformation alone: it holds whatever the classifier and the data are, and it gives no reason to expect the rescaled probabilities to be better calibrated.
- The source uses it to argue that temperature scaling, unlike the binning methods, cannot hurt accuracy; the calibration itself still depends on the validation set on which $T$ is fitted.
- The temperature is a single parameter for all classes, so the transformation changes only how sharply the distribution concentrates, not which class is largest.
