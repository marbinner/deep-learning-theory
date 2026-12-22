---
type: assumption
summary: "The loss as a function of the prediction and the penalty as a function of one weight have four continuous derivatives, of which the second to the fourth are bounded, and neither need be convex."
axis: objective
source: "[[bosch2026frozen]]"
locator: "Theorem 7.5"
review: draft
---

The training objective is a sum of a loss on each prediction and a penalty on each weight. Both are four times continuously differentiable, and their second, third and fourth derivatives are bounded. Neither has to be convex.

```quote
with $\ell(\cdot;y)$, $r\in C^{4}$ having bounded second to fourth derivatives and no convexity assumption.
```
