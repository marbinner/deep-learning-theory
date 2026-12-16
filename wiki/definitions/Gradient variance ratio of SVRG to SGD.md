---
type: definition
kind: quantity
summary: The ratio of the variance of the SVRG gradient estimate to the variance of the stochastic gradient estimate used by SGD, with ratios below one indicating variance reduction.
source: "[[defazio2019ineffectiveness]]"
locator: "Section 3"
review: draft
---

For the [[Stochastic variance reduced gradient|SVRG]] estimator and the stochastic gradient used by [[Stochastic gradient descent (definition)|SGD]] under the section's training recipe (batch size 128) at the same parameters, the **gradient variance ratio of SVRG to SGD** is the variance of the SVRG gradient estimate divided by the variance of the SGD gradient estimate. A ratio below one means that SVRG reduces the variance; ratios around two mean that the control variate is uncorrelated with the stochastic gradient and the variance increases.

```quote
To illustrate the degree of variance reduction
achieved by SVRG on practical problems, we directly computed the variance
of the SVRG gradient estimate, comparing it to the variance of the
stochastic gradient used by SGD. [...]
Ratios below one indicate that variance reduction is occurring, whereas
ratios around two indicate that the control variate is uncorrelated
with the stochastic gradient, leading to an increase in variance.
For SVRG to be effective we need a ratio below $1/3$ to offset the
additional computational costs of the method.
```

## Remarks

- The source measures the ratio during a run of SVRG, at multiple points within each epoch, and estimates the variance with a pass over the full dataset; some noise remains from data augmentation (Section 3).
- The source states that a ratio below $1/3$ is needed for SVRG to offset its additional computational cost.
