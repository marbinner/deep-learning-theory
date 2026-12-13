---
type: assumption
summary: The weights of a linear teacher on its features are independent normal draws with mean zero and one variance, and the test loss is averaged over them.
axis: target
source: "[[bahri2024explaining]]"
locator: "Section 2.3"
review: draft
---

The target is a linear combination of the teacher's features whose weights are independent normal draws with mean zero and a common variance, one over the number of features. The test loss is the average over these draws, so the target has the same expected weight on every feature, and its expected share of the variance along a feature is that feature's variance.

```quote
The teacher weights, $\omega_{M}$, are sampled from a Normal distribution $\omega\sim\mathcal{N}(0,1/S)$ and are averaged over in the test loss.
```

## Remarks

- The source writes the weights as `ω_M` and the number of teacher features as `S`. With equal variances the average of the loss depends on the teacher only through the second moments of the features.
