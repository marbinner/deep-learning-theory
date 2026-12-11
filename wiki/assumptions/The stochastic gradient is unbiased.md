---
type: assumption
summary: The stochastic gradient at every step has the gradient of the objective at the current iterate as its expectation.
axis: algorithm
source: "[[zou2019sufficient]]"
locator: "Assumption (A3)"
review: draft
---

The stochastic gradient $g_t$ used at step $t$ of the run, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], is an unbiased estimate of the gradient of the objective at the iterate it is evaluated at:

$$\mathbb{E}\,[ g_t ] = \nabla_\theta \mathcal{L}(\theta_t) ,$$

the expectation over the draw of the minibatch at that step. The source lists the condition as one of the assumptions commonly used for analysing the convergence of a stochastic algorithm for non-convex problems.

```quote
The stochastic gradient $\bm{g}_{t}$ is an unbiased estimate, i.e., $\mathbb{E}\,[\bm{g}_{t}]=\bm{\nabla}\!{f}_{t}(\bm{x}_{t})$; [...] The second-order moment of stochastic gradient $\bm{g}_{t}$ is uniformly upper-bounded, i.e., $\mathbb{E}\,\|\bm{g}_{t}\|^{2}\leq G$.
```

## Remarks

- The source writes the objective `f_t`, the point `\bm{x}_t` and the stochastic gradient `\bm{g}_t`; the wiki writes $\mathcal{L}$, $\theta_t$ and $g_t$.
- The condition is about the mean of the noise at the current iterate only; it says nothing about its variance, which [[The stochastic gradient has bounded second moment]] bounds separately.
- With a minibatch drawn uniformly from the training set, the average gradient of the batch is unbiased for the gradient of the training objective; the source states the condition as an assumption on the estimator rather than deriving it from the sampling.