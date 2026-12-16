---
type: definition
kind: quantity
summary: The squared Euclidean distance between an iterate and a minimizer of the training objective.
source: "[[defazio2014saga]]"
locator: "Section 2, unnumbered display; Section 5, Corollary 1"
review: draft
---

For a training objective $\mathcal{L}$ with minimizer $\theta^\star$ and an iterate $\theta_k$ at step $k$, the **squared distance to the minimizer** is

$$\lVert \theta_k - \theta^\star \rVert^2 .$$

It measures the progress of an optimization algorithm in the parameter space, and for a strongly convex objective it bounds the suboptimality of the iterate through the lower curvature constant.

```quote
In the strongly convex case, when a step size of $\gamma=1/(2(\mu n+L))$ is chosen, we have the following convergence rate in the composite and hence also the non-composite case:

$$\mathbb{E}\left\|x^{k}-x^{*}\right\|^{2}\leq\left(1-\frac{\mu}{2(\mu n+L)}\right)^{k}\left[\left\|x^{0}-x^{*}\right\|^{2}+\frac{n}{\mu n+L}\left[f(x^{0})-\left\langle f^{\prime}(x^{*}),x^{0}-x^{*}\right\rangle-f(x^{*})\right]\right].$$
```

## Remarks

- The source writes the parameters as `x`, the minimizer as `x^*` and the step index as `k`; the wiki writes $\theta$, $\theta^\star$ and $k$.
