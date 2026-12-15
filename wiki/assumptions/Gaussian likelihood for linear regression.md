---
type: assumption
summary: The labels of the linear regression model are Gaussian around a linear function of the Fourier features, with variance one in the well-specified setting.
axis: objective
source: "[[zhang2024if]]"
locator: "Appendix C.1"
review: draft
---

The likelihood of a label given the Fourier features is Gaussian with mean the inner product of the coefficient vector and the features. In the baseline setting its variance is one; in the misspecified likelihood settings the source uses variance 0.15 or 3.0.

```quote
No misspecification: likelihood $p(y|{\boldsymbol{x}},{\boldsymbol{\theta}})=\mathcal{N}({\boldsymbol{\theta}}^{T}{\boldsymbol{x}},1.0)$, prior $p({\boldsymbol{\theta}})=\mathcal{N}(0,2)$. This is the baseline for comparison.
```

## Remarks

- The Gaussian likelihood and the Gaussian prior together give a closed-form posterior predictive (Appendix C.1).
- The source also considers a misspecified likelihood with a variance smaller or larger than the data-generating variance.
