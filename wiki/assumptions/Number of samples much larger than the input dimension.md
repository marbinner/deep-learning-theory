---
type: assumption
summary: The number of samples grows faster than any constant multiple of the input dimension.
axis: regime
source: "[[baek2023asymptotics]]"
locator: "Section 3.2"
review: draft
---

With $n$ the number of training samples and $d$ the input dimension, $n/d \to \infty$: the number of samples grows faster than any constant multiple of the input dimension and of the number of features.

```quote
- 2.

Large sample models where $\psi_{2}\to\infty$. The number of samples grows faster than any constant multiple of the number of parameters.
```

## Remarks

- [[baek2023asymptotics]] call it the large sample regime and describe it as the one closer to the classical regime of asymptotic statistics, where only the number of samples diverges; it is weaker than [[proportional asymptotics]], which fixes $n/d$ to a finite constant.
- Under it the ratio of samples to features diverges, so the estimator is no longer interpolating and the ridge penalty that minimizes the risk goes to zero.