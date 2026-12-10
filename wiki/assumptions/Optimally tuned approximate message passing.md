---
type: assumption
aliases: [AMP is the algorithm]
summary: The estimate is produced by the approximate message passing iteration with its state-evolution-chosen nonlinearity, and not by another algorithm.
axis: algorithm
source: "[[donoho2009message]]"
locator: "Section I-I, equation (13)"
frameworks: ["[[Approximate message passing]]"]
review: draft
---

The estimate of the signal is produced by [[Approximate message passing (algorithm)]]: the iteration of the definition, run with the scalar nonlinearity that the prior of the signal prescribes, and with the threshold parameter that its [[State evolution of approximate message passing|state evolution]] picks (equation (13) of the source).

```quote
However, SE provides a natural strategy to tune MP and AMP (i.e. to choose the free parameter $\lambda$): simply use the value achieving the maximum in eqn [13]. [...] An inappropriately tuned version of MP/AMP will not perform well compared to other algorithms, for example LP-based reconstructions.
```

The first quoted sentence supports the statement: the threshold parameter is the value achieving the maximum of equation (13) (Section I-I of the source).

## Remarks

- The condition is the algorithm axis of the compressed-sensing statements of this wiki: [[The state-evolution phase boundary equals the compressed-sensing phase boundary of linear programming]] holds under it, and the AMP-based learning results of [[Approximate message passing]] hold under it too.
- The source states the tracking property for AMP (Section I-H) and the failure of plain iterative thresholding (Section I-F); it says nothing about other algorithms tuned the same way.