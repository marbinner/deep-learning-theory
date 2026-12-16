---
type: assumption
summary: The two halves of the parameters of a diagonal linear network start equal coordinate by coordinate, so the model starts at zero output.
axis: initialization
source: "[[lyu2025heavy]]"
locator: "Section 3"
review: draft
---

The two halves of the parameters of the diagonal linear network start with equal entries, $w_{+,j}(0) = w_{-,j}(0)$ for every coordinate $j$, so that the initial predictor coefficient $w_+^2 - w_-^2$ is zero.

```quote
In this section, we focus on this model with $\mathbf{w}_{+;j}(0)=\mathbf{w}_{-;j}(0)$.
```

## Remarks

- This is a symmetric initialization without requiring the common value to be the same across coordinates; [[Uniform initialization of a diagonal linear network]] is the special case in which both halves are a constant vector of one positive scale.
- In the source's other factorization, with coefficient vector the entrywise product of two factors, equal halves correspond to starting one factor at zero.
