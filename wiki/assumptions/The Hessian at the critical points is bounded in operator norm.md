---
type: assumption
aliases: [Bounded Hessian]
summary: The Hessian of the training objective has an operator norm bounded by a constant everywhere on the parameter space.
axis: objective
source: "[[panageas2016gradient]]"
locator: "Section 2, Theorem 2"
review: draft
---

The training objective $\mathcal{L}$ is twice continuously differentiable and its Hessian is bounded in operator norm by a constant $U > 0$ at every parameter vector,

$$\sup_{\theta \in \mathbb{R}^p} \lVert H(\theta) \rVert \le U < \infty ,$$

with $\lVert \cdot \rVert$ the operator norm of the matrix and $H$ the Hessian of the objective. For a twice continuously differentiable objective this is the same as saying that every eigenvalue of every Hessian lies in $[-U, U]$, so it is [[Bounded curvature of the training objective]] with the lower bound $C = -U$, and it is [[Lipschitz gradient of the training objective]] with the constant $U$: by the mean value theorem a bound on the Hessian bounds the change of the gradient ([[panageas2016gradient]], Lemma 5) and a Lipschitz gradient bounds the Hessian ([[panageas2016gradient]], Lemma 7), so on an open convex domain the two conditions are equivalent.

```quote
Let $f:\mathbb{R}^{N}\to\mathbb{R}$ be a twice continuously differentiable function and $\sup_{\mathbf{x}\in\mathbb{R}^{N}}\left\|\nabla^{2}f(\mathbf{x})\right\|_{2}\leq L<\infty$. [...] The set of initial conditions $\mathbf{x}\in\mathbb{R}^{N}$ so that gradient descent with step-size $0<\alpha<1/L$ converges to a strict saddle point is of (Lebesgue) measure zero, without the assumption that critical points are isolated.
```

> [!notation]
> - $U$ — the upper bound on the curvature of the objective: the constant of the Lipschitz gradient, equal to the largest magnitude of an eigenvalue of its Hessian.

## Remarks

- The source writes the objective `f`, the parameter vector `x`, the space of its parameters with a number of them written `N` and the bound `L`; the wiki writes $\mathcal{L}$, $\theta$, $\mathbb{R}^p$ and $U$, since $L$ is the depth of a network in this wiki ([[Bounded curvature of the training objective]]).
- The condition is assumed everywhere and not only along the trajectory, which is what the source's use of the mean value theorem needs; the source states the condition on an objective and says nothing about the loss of a network, so a statement that uses this condition says whether the bound is assumed everywhere or along the run.
- [[du2017gradient]] assume more: a bound on the value of the objective, a bound $\ell$ on the gradient's Lipschitz constant and a bound on the Lipschitz constant of the Hessian, which bounds how fast the curvature changes. The two conditions are not interchangeable, and the two theorems pull in opposite directions: [[du2017gradient]]'s Theorem 4.1 holds for constants at most polynomial in the dimension, and the paper does not rule out gradient descent being fast on particular functions with special structure (its Section 6).
- The source's Theorem 3 relaxes the condition to an open convex set on which the domain is forward invariant under one step of gradient descent, which is what its Section 4.2 example needs; the statement on this page is the source's Theorem 2, the version on the whole space.