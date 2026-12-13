---
type: assumption
summary: The examples are drawn from a distribution whose support is bounded, so every input and every label is bounded by a constant.
axis: data
source: "[[ferbach2024proving]]"
locator: "Assumption 1"
review: draft
---

The data distribution $\mathcal{D}$ of the pairs $(x, y)$ has a bounded support: there is a constant that bounds the norm of every input and the size of every label that it can produce.

```quote
The non-linearity $\sigma$ is bounded Lipschitz and the data distribution has a bounded support.
```

## Remarks

The source writes the data distribution as `P`; this wiki writes $\mathcal{D}$. Its distribution is over pairs of an input and a label, so the condition bounds the labels as well as the inputs.
