---
type: assumption
summary: "The functions that a first-order method applies to each coordinate between two multiplications by the data matrix are Lipschitz with a constant that does not depend on the size."
axis: algorithm
source: "[[dandi2026rigorous]]"
locator: "Section 1.4, assumption (A3)"
uses: ["[[General first-order method on a data matrix]]"]
review: draft
---

In a [[General first-order method on a data matrix]], all functions $F_t$ and $G_t$ are Lipschitz, with one constant for every size of the problem.

```quote
The functions $F_{t},G_{t}$ are $L$-Lipschitz, where $L$ is a constant independent of $N.$
```

## Remarks

- For gradient descent on a generalized linear model, $F_t$ is the derivative of the loss in the prediction, with the label written as a function of the planted projection. The condition asks that this derivative be Lipschitz in the prediction, in the planted projection and in the noise.
- The noise that enters $F_t$ and $G_t$ is standard Gaussian in the source, which says that this is no restriction.
