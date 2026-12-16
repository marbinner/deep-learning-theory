---
type: assumption
summary: The variational inequality has a proper lower semi-continuous strongly convex regularizer, an unbiased almost surely monotone Lipschitz sampled operator, and bounded operator variance at the solution.
axis: objective
source: "[[mishchenko2020revisiting]]"
locator: "Theorem 2 and Assumption 4"
uses: ["[[Same-sample stochastic extragradient]]"]
review: draft
---

The objective of the variational inequality has a proper lower semi-continuous $\mu$-strongly convex regularizer $g$ mapping into $\mathbb{R}\cup\{+\infty\}$, the sampled operator $F(\cdot;\xi)$ is unbiased, $\mathbb{E}_\xi F(\cdot;\xi)=F(\cdot)$, almost surely monotone and $G$-Lipschitz, and the variance of the sampled operator at the solution is bounded: there is $\varsigma>0$ such that $\mathbb{E}\lVert F(u^\star;\xi)-F(u^\star)\rVert^2\le\varsigma^2$, where $u^\star$ is the solution. This is the problem setting of Theorem 2 of [[mishchenko2020revisiting]].

```quote
Assume that $g$ is a $\mu$-strongly convex function, operator
$F(\cdot;\xi)$ is almost surely monotone and $L$-Lipschitz,
and that its variance at the optimum $x^{*}$ is bounded by constant, $\mathbb{E}\|F(x^{*};\xi)-F(x^{*})\|^{2}\leq\sigma^{2}$.

[...]

In any case, throughout the work we assume that we sample unbiased estimates $F(\cdot;\xi)$ of $F(\cdot)$ such that $\mathbb{E}_{\xi}F(\cdot;\xi)=F(\cdot)$.

[...]

Function $g\colon\mathbb{R}^{d}\rightarrow{\mathbb{R}}\cup\{+\infty\}$ is
lower semi-continuous and $\mu$-strongly convex for $\mu\geq 0$, i.e., for all $x,y\in\mathbb{R}^{d}$ and any $h\in\partial g(y)$
```

> [!notation]
> - $g$ — the proper lower semi-continuous $\mu$-strongly convex regularizer of the variational inequality, mapping into $\mathbb{R}\cup\{+\infty\}$.
> - $F(\cdot;\xi)$ — the sampled monotone and $G$-Lipschitz operator.
> - $u^\star$ — the solution of the variational inequality.
> - $\xi$ — the random sample index of the sampled operator.
> - $\mu$ — the strong convexity constant.
> - $G$ — the Lipschitz constant of the sampled operator.
> - $\varsigma^2$ — the variance bound of the sampled operator at the solution.

## Remarks

- The condition on the variance is at the solution only, not uniformly over all parameters; the source presents this as weaker than the uniform bounded-variance assumption.
- The bilinear game on an unconstrained domain does not satisfy the bounded-variance condition when the noise scales with the parameter norm, which is the point of the divergence example of [[chavdarova2019reducing]].
