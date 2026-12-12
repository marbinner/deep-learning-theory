---
type: definition
kind: property
summary: A risk curve has multiple descent when it has more than one local maximum as a measure of model capacity grows.
source: "[[chen2021multiple]]"
locator: "Section 3, Local Maximum and Multiple Descent"
review: draft
---

A curve of risk against a measure of model capacity, such as the number of features $d$, has **multiple descent** when it has a local maximum at more than one value of the capacity. A local maximum at $d$ is a value for which the risk at $d$ exceeds the risk at both neighbouring values, $R_{d-1} < R_d$ and $R_d > R_{d+1}$. A single descent has one local maximum; a curve with two or more has multiple descent, of which double descent is the case of two.

```quote
Throughout the paper, we say that a local maximum occurs at a dimension $d\geq 1$ if $L_{d-1}<L_{d}$ and $L_{d}>L_{d+1}$.
Intuitively, a local maximum occurs if there is an increasing stage of the generalization loss, followed by a decreasing stage, as the dimension $d$ grows.
Additionally, we define $L_{0}\triangleq-\infty$.
If the generalization loss exhibits a single descent, based on our definition, a unique local maximum occurs at $d=1$. For a double-descent generalization curve, a local maximum occurs at two different dimensions. In general, if we observe local maxima at multiple dimensions, we say there is a multiple descent.
```

## Remarks

- The definition is about the shape of a curve, not about its cause: a curve with several peaks has multiple descent whether the peaks come from the data distribution, the estimator or the training algorithm.
- The source defines the local maximum on the discrete sequence of dimensions; for a curve in a continuous capacity the same definition applies with the two neighbouring values on either side.
- Double descent is the case of two local maxima, which includes the curve that first rises and then falls once below the interpolation threshold and again above it; the count depends on where the curve starts.
