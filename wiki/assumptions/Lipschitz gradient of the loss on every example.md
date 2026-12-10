---
type: assumption
summary: The gradient of the loss of every example is Lipschitz in the parameters, with the same constant for all examples.
axis: objective
source: "[[hardt2016train]]"
locator: "Definition 3.6"
review: draft
---

For every example $(x,y)$ the gradient of the loss in the parameters is Lipschitz with constant $\Lambda > 0$:

$$\lVert \nabla_\theta \ell\bigl(f(x;\theta), y\bigr) - \nabla_\theta \ell\bigl(f(x;\theta'), y\bigr) \rVert \le \Lambda \, \lVert \theta - \theta' \rVert \qquad \text{for all } \theta, \theta' .$$

For a twice continuously differentiable loss this says that the largest eigenvalue of its Hessian in the parameters is at most $\Lambda$ in magnitude.

```quote
A function $f\colon\Omega\to\mathbb{R}$ is
$\beta$-smooth if for all for all $u,v\in\Omega$ we have

$$\|\nabla f(u)-\nabla f(v)\|\leq\beta\|u-v\|\,.$$
```

> [!notation]
> - $\Lambda$ — the upper bound on the curvature of the loss of one example: the constant of its Lipschitz gradient in the parameters.

## Remarks

- The source writes the smoothness constant `β` and the loss `f`; the wiki writes $\Lambda$. The curvature bound of the whole training objective is a different quantity, declared in [[Lipschitz gradient of the training objective]], and the two need not be equal.
- The condition is uniform over the examples: the same constant bounds every loss. If every per-example loss has a Lipschitz gradient with constant $\Lambda$, the training objective, their average, has one with the same constant.
- It enters the stability proofs through expansiveness: a gradient step on a $\Lambda$-smooth loss expands the distance between two parameter vectors by at most a factor $1 + \eta \Lambda$.