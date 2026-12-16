---
type: definition
kind: procedure
summary: "Predicting one coordinate of an observed vector from all other coordinates by linear regression and using the predicted value as its representation."
axis: objective
source: "[[zhang2021inductive]]"
locator: "Section 4.1"
review: draft
---

**Masked regression** predicts one coordinate of an observed vector from all the other coordinates by linear regression and uses the predicted value as the representation of that coordinate. For an observed vector, masked regression on one coordinate regresses that coordinate on the vector of all the other coordinates and takes the linear regression prediction as its representation.

```quote
In this Gaussian graphical model, the MLM is analogous to regressing each coordinate of ${\mathbf{X}}$ from all other coordinates, which we refer to as masked regression. [...] We now study the behavior of masked regression through the representation ${\mathbf{x}}_{\text{mask},i}$ that is obtained by applying masked regression on the $i$th coordinate of ${\mathbf{X}}$ and using the predicted values.
```

## Remarks

- The source compares masked regression with the masked language modelling objective by treating the conditional prediction of a coordinate from all others as the ideal version of predicting a masked token; the regression here is a linear least-squares procedure on the Gaussian conditional distribution.
- Unlike [[Masked language modelling]], this is a mathematical surrogate for the conditional expectation estimated by a model, not a loss on discrete tokens.
