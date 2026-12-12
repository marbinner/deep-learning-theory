---
type: definition
kind: object
summary: A binary classification task on inputs uniform in the square from minus one to one, labelled positive in the quadrant where the first coordinate is negative and the second positive.
axis: [data, target]
source: "[[ainsworth2023git]]"
locator: "Appendix A.6"
review: draft
---

The **quadrant classification task** is the binary classification task whose inputs are drawn uniformly from $[-1,1]^2$, with label $y = 1$ when $x_1 < 0$ and $x_2 > 0$, and $y = 0$ otherwise. A classifier is perfect on the task when it predicts the label of every input.

```quote
Consider a simple 2-dimensional classification task. Our data points are drawn ${\bm{x}}\sim\text{Uniform}([-1,1]^{2})$ and $y=\bm{1}_{x_{1}<0\text{ and }x_{2}>0}$. Figure 7 provides a visualization of a sample of such data.
```

## Remarks

- The task is a conjunction of two half-space tests. Its positive region is one quadrant of the square, and a network that computes it has to test the sign of both coordinates.
- [[ainsworth2023git]] uses the task only to construct two networks that both fit it perfectly and cannot be connected by a permutation; it is not a benchmark, and no accuracy on it is reported.
