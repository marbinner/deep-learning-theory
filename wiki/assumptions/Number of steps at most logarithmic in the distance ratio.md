---
type: assumption
summary: The number of steps is small relative to the logarithm of the ratio of the distance to the solution to the scale of the first step.
axis: regime
source: "[[mishchenko2023prodigy]]"
locator: "Section 3"
review: draft
---

The number of steps $T$ is at most of the order of the logarithm of the ratio of the [[Distance to the solution|distance to the solution]] $D$ to the size of the first step,

$$T < \log\!\left( \frac{D}{\lVert \theta_1 - \theta_0 \rVert} \right) ,$$

where $\theta_1$ is the first iterate of the method. This is the range in which the source's construction gives its lower bound; for larger numbers of steps the source states that a more general lower bound is an open problem.

```quote
The primary consequence of this difference is that our construction only tells us that hard problems exist for $n$ small relative to $D/d_{0}$, of the scale $n<\log(D/d_{0})$. It remains an open problem to show a more general lower bound for larger $n$.
```

> [!notation]
> - $T$ — the number of steps taken so far.

## Remarks

- The source writes the scale of the initial step as `d_0` and describes it as the size of the step from `x_0` to `x_1`, which the wiki writes $\lVert \theta_1 - \theta_0 \rVert$.
- The source does not fix the base of the logarithm in this sentence; the bound of Theorem 4 uses $\log_2$ of the same ratio.
- The theorem itself is stated for every number of steps, with the distance chosen by the oracle; this condition records the range in which the source says the construction establishes hardness.
