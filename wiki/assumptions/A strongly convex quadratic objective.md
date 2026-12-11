---
type: assumption
summary: The training objective is a quadratic function of the parameters with a positive-definite Hessian and a unique minimizer.
axis: objective
source: "[[bottou2018optimization]]"
locator: "Section 6, Equation (6.2) and the paragraph after it"
implies: ["[[Strong convexity of the training objective]]"]
review: draft
---

The training objective is a **quadratic** function of the parameters whose Hessian is positive definite, so that it is strongly convex and has a unique minimizer.

```quote
For instance, when $F$ is a strongly convex quadratic with unique minimizer $w_{*}$, the full gradient method (6.1) generally requires many iterations to approach the minimizer
```

## Remarks

- The source states the condition inside the argument for the one-step Newton result, and not as a numbered assumption; it writes the objective as `F` and the parameters as `w`.
- The condition is stronger than [[Strong convexity of the training objective]]: a quadratic with a positive-definite Hessian has every eigenvalue bounded below, which is what the one-step argument uses.