---
type: assumption
summary: "The training input vectors are linearly independent when there are at most d of them, and any d of them are independent when there are more."
axis: data
source: "[[alexandr2025constraining]]"
locator: "Section 4.1"
review: draft
---

The $n$ training inputs in $\mathbb{R}^d$ are in **linear general position**: if $n \le d$, all $n$ input vectors are linearly independent; if $n > d$, any $d$ of them are linearly independent.

```quote
We also assume that the points in $X$ are in general position. If $m\leq n_{0}$, this means that all data vectors are linearly independent, and if $m>n_{0}$, this means that any $n_{0}$ data vectors are linearly independent.
```

## Remarks

- The source calls this simply general position, with $m$ the number of data points and $n_0$ the input dimension; this page says *linear* general position to distinguish it from [[Inputs in general position]], which is a different condition on the columns of a design matrix.
- The source notes that any dataset can be brought into general position by adding an arbitrarily small amount of noise, and that failure of the condition only adds linear dependencies among the output columns (Section 4.1).
- The condition is required for the description of the ReLU output variety in [[ReLU output variety of a bias-free network in the single-block case]]; without it the ideal has additional linear equations.
