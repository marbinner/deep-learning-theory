---
type: assumption
aliases: [Interpolating model, Zero training error]
summary: The learned model fits every training example exactly.
axis: trajectory
source: "[[bahri2024explaining]]"
locator: "Section 2.2.1 and Theorem 2"
review: draft
---

The learned model fits every training example exactly: $f(x_i) = y_i$ for $i = 1, \dots, n$.

```quote
We further consider well-trained models, i.e. models that interpolate all training data.
```

## Remarks

- The condition is on what training returns. With [[more parameters than samples]] a model can fit its training data exactly. Whether training makes it do so, the setup does not say.
- [[Convergence to a global minimum that fits the data]] says more: that training converges, and that its limit interpolates.
