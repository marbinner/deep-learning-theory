---
type: assumption
summary: The encoder of a cross-layer transcoder is drawn uniformly from an interval set by the number of features, and its decoder uniformly from one set by the number of layers and the model dimension.
axis: initialization
source: "[[Ameisen et al. 2025]]"
locator: "CLT Implementation Details, ML details"
review: draft
---

A [[Cross-layer transcoder]] is initialized by drawing each encoder parameter uniformly from the interval from $-1/\sqrt{m}$ to $1/\sqrt{m}$, where $m$ is the number of features in a layer, and each decoder parameter uniformly from the interval from $-1/\sqrt{L d}$ to $1/\sqrt{L d}$, where $L$ is the number of layers and $d$ the model dimension.

```quote
Encoder parameters are initialized by sampling from U(\frac{-1}{\sqrt{\text{n\_features}}}, \frac{1}{\sqrt{\text{n\_features}}}) and decoder parameters are initialized by sampling from U(\frac{-1}{\sqrt{\text{n\_layers}\,\cdot\,\text{d\_model}}}, \frac{1}{\sqrt{\text{n\_layers}\,\cdot\,\text{d\_model}}}).
```

## Remarks

- The source writes `n_features` for $m$, `n_layers` for $L$ and `d_model` for $d$.
- The initialization is part of the training setup that the source reports in its appendix; the statement of the finding that cites this condition is about the trained transcoder, not about the initialization.
