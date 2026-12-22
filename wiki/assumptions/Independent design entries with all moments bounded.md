---
type: assumption
summary: "The entries of the inputs are independent with mean zero and variance one, and every moment is bounded by a constant that does not depend on the dimension."
axis: data
source: "[[fan2026highdimensional]]"
locator: "Assumption 2.2(b)"
implies: ["[[Random design with independent entries]]"]
review: draft
---

The coordinates of all inputs are independent random variables of mean zero and variance one. For every order there is a constant, the same for all coordinates and all dimensions, that bounds the absolute moment of that order. The entries need not have the same distribution.

```quote
$\mathbf{x}_{1},\ldots,\mathbf{x}_{n}\in\mathbb{R}^{d}$ are independent samples. Each data vector $\mathbf{x}_{i}=(x_{i1},\ldots,x_{id})\in\mathbb{R}^{d}$ has independent entries with
```

## Remarks

- The source divides the entries by $\sqrt d$, so that an input has a norm of order one. This note states the condition for entries of variance one.
