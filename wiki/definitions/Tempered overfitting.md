---
type: definition
kind: property
summary: A way for a rule that interpolates noisy data to overfit, in which the limiting error is above the Bayes error and below one half.
source: "[[manoj2023interpolation]]"
locator: "Section 5"
review: draft
---

A learning rule that interpolates noisy training data **overfits in a tempered way** if, as the sample size grows, its expected error tends to a limit that is strictly larger than the Bayes error and strictly smaller than one half. The interpolation then costs something — the rule is not consistent, and its error does not tend to the best error any predictor can reach — but the error stays below the error of random guessing, so the overfitting is neither benign nor catastrophic.

```quote
For MDL interpolation in the presence of random label noise, we provide a precise characterization of the effect of overfitting. In this case, unlike the optimally tuned SRM, which converges to the Bayes optimal predictor, the interpolating $\mathsf{MDL}$ predictor will converge to sampling from the posterior, yielding up to twice the Bayes error. [...] This is a “tempered” behavior, where for any non-trivial Bayes error $0\leq L^{\star}\leq 0.5$, the limiting MDL error $L^{\star}<\ell_{\mathsf{samp}}(L^{\star})<0.5$ is strictly worse than Bayes, but still provides an edge over random guessing.
```

## Remarks

- The source uses the term for the behaviour it proves of the interpolating minimum description length rule, and compares it with the behaviour of the nearest-neighbour rule and with the observed behaviour of some networks.
- The property is about the limit of the expected error as the sample size grows, not about the error at one sample size: a rule can overfit at every finite sample size and still be tempered.
- It is a property of a learning rule in a setting, so it is what a result shows rather than a condition a result holds under.
