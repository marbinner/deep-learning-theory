---
type: definition
kind: property
summary: A loss function is symmetric when its values over the classes sum to the same constant for every input and every classifier.
axis: objective
source: "[[ghosh2017robust]]"
locator: "Section 3, Eq. (2)"
review: draft
---

A loss function $\ell$ for classification over $C$ classes is **symmetric** if there is a constant $\kappa$ such that for every input $x$ and every classifier $f$

$$\sum_{i=1}^{C} \ell(f(x), i) = \kappa .$$

> [!notation]
> - $C$ — the number of classes.
> - $\kappa$ — the constant that the sum of the loss over the classes equals.

```quote
We call a loss function $L$ symmetric if it satisfies, for some constant $C$,

$$\sum_{i=1}^{k}L(f(\mathbf{x}),i)=C,\ \forall\mathbf{x}\in\mathcal{X},\forall f.$$

(2)
```

## Remarks

- The source writes the number of classes as `k`, the loss as `L` and the constant of the sum as `C`; this note writes $\ell$ for the loss, $C$ for the number of classes, as the wiki does elsewhere, and $\kappa$ for the constant, so that the two are not confused.
- The condition is on the loss alone: it says nothing about the data, the classifier class or the training algorithm.
- The mean absolute error satisfies it, and the categorical cross-entropy and the mean squared error do not (Section 3 of [[ghosh2017robust]]).
