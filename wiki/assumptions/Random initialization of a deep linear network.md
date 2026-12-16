---
type: assumption
summary: "The weight matrices of the deep linear network are drawn from a random initialization; the source does not specify the distribution."
axis: initialization
source: "[[nar2018step]]"
locator: "Corollary 1"
models: ["[[Deep linear network]]"]
review: draft
---

The weight matrices of the [[Deep linear network (definition)|deep linear network]] are drawn from a random initialization. The source states its step-size bound for gradient descent with random initialization and does not specify the distribution in the statement of Theorem 1 or Corollary 1.

```quote
For the minimization problem in Theorem 1, the gradient descent algorithm with random initialization can converge to a global optimum only if the step size $\delta$ satisfies
$$\delta\leq{2\over L\rho(R)^{2(L-1)/L}},$$
(4)
where $\rho(R)$ is the largest singular value of $R$.
```

## Remarks

- The source uses the condition in Theorem 1 and Corollary 1; it does not say whether the bound is different for a deterministic initialization.
- The source writes the step size as `δ` and the target matrix as `R`.
