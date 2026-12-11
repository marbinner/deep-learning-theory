---
type: assumption
summary: Each training input is drawn independently from a distribution on the unit cube whose Lebesgue density is bounded below and above by positive constants.
axis: data
source: "[[schmidt2020nonparametric]]"
locator: "Theorem 3"
review: draft
---

Each training input is drawn independently from a distribution on the cube $[0,1]^d$ whose Lebesgue density is bounded below and above by positive constants: no region of the cube carries much more or much less probability than a set of the same volume.

```quote
Consider the nonparametric regression model (1) with $\mathbf{X}_{i}$ drawn from a distribution with Lebesgue density on $[0,1]^{d}$ which is lower and upper bounded by positive constants.
```

## Remarks

- Read from the two theorem statements: Theorem 3 assumes the density bounded above and below, while Theorem 1 assumes only model (1), which does not restrict the density; the paper does not draw this comparison.
- The uniform design on $[0,1]^d$ of Section 5 of the source meets this condition: a constant density is bounded below and above by positive constants.