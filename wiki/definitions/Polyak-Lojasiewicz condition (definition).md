---
type: definition
kind: property
aliases: [Polyak-Lojasiewicz inequality, PL condition, PL inequality]
title: "Polyak–Łojasiewicz inequality"
summary: The squared gradient of the objective is at least a positive constant times its excess over the optimal value, at every point of a set of parameters.
axis: objective
source: "[[karimi2016linear]]"
locator: "Section 2, Eq. (3)"
review: draft
---

The training objective $\mathcal{L}$ satisfies the **Polyak–Łojasiewicz inequality** with constant $\mu > 0$ on a set $\mathcal{S}$ of parameters if

$$\frac{1}{2} \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^2 \ge \mu \bigl( \mathcal{L}(\theta) - \mathcal{L}^\star \bigr) \qquad \text{for every } \theta \in \mathcal{S},$$

where $\mathcal{L}^\star$ is the smallest value of the objective. The inequality asks that the gradient grow at least as fast as the square root of the excess loss as the parameters move away from the best ones. When $\mathcal{S}$ is the whole parameter space it is the global form; when $\mathcal{S}$ is a ball it is a local condition on the part of the space that a run visits.

```quote
We also assume that the optimization problem has a non-empty solution set $\mathcal{X}^{*}$, and we use $f^{*}$ to denote the corresponding optimal function value. We will say that a function satisfies the PL inequality if the following holds for some $\mu>0$, $$\frac{1}{2}||\nabla f(x)||^{2}\geq\mu(f(x)-f^{*}),\quad\forall~x.$$ (3) This inequality simply requires that the gradient grows faster than a quadratic function as we move away from the optimal function value. Note that this inequality implies that every stationary point is a global minimum. But unlike SC, it does not imply that there is a unique solution.
```

> [!notation]
> - $\mu$ — the Polyak–Łojasiewicz constant: how fast the squared gradient grows with the excess loss.
> - $\mathcal{S}$ — the set of parameters on which the inequality is assumed to hold. It is not the training sample $S$.

## Remarks

- The source writes the objective `f`, its argument `x` and the optimal value `f^{*}`; the wiki writes $\mathcal{L}$, $\theta$ and $\mathcal{L}^\star$. The constant $\mu$ is the one of the inequality here; [[Strong convexity of the training objective]] declares a $\mu$ of its own, and the two take the same value on an objective that is both strongly convex and satisfies the inequality with the constant of its curvature.
- Every stationary point is then a global minimum, so the condition rules out sub-optimal local minima without making the objective convex; it does not make the minimizer unique. [[karimi2016linear]] notes that a typical deep network has sub-optimal stationary points and is therefore not invex, so the inequality cannot hold on its whole parameter space.
- The condition is on the objective as a function of the parameters, whatever data and network it comes from, so it is no part of a model. [[liu2022loss]] state the inequality for a non-negative loss as $\lVert \nabla \mathcal{L} \rVert^2 \ge \mu \mathcal{L}$, with their constant twice the one here — with the minimum at zero this note's form is $\lVert \nabla \mathcal{L} \rVert^2 \ge 2\mu \mathcal{L}$ — and call it PL$^\ast$ when it holds only on a set.
