---
type: assumption
summary: The Hessian of the objective has a norm at each point bounded by a constant plus a multiple of the gradient's norm there.
axis: objective
source: "[[zhang2020why]]"
locator: "Definition 1"
review: draft
---

The training objective $\mathcal{L}$ has **curvature growing at most linearly with the gradient norm** when it is twice differentiable and there are constants $L_0 > 0$ and $L_1 > 0$ such that at every $\theta$

$$\lVert \nabla_\theta^2 \mathcal{L}(\theta) \rVert \le L_0 + L_1 \lVert \nabla_\theta \mathcal{L}(\theta) \rVert .$$

At a point where the gradient is small the curvature is at most about $L_0$; where the gradient is large the curvature may grow in proportion to it.

```quote
#### Definition 1 .

A second order differentiable function $f$ is $(L_{0},L_{1})$-smooth if

$$\|\nabla^{2}f(x)\|\leq L_{0}+L_{1}\|\nabla f(x)\|.$$

(2)
```

> [!notation]
> - $L_0$ — the constant part of the smoothness bound: the rate at which the gradient may change where the gradient is small.
> - $L_1$ — the coefficient of the gradient norm in the smoothness bound: how much faster the gradient may change where the gradient is large.

## Remarks

- The source writes the objective `f`, the parameters `x`, and `(L_0,L_1)`-smoothness for this condition; this note writes $\mathcal{L}$ and $\theta$, as the [[Notation]] does, and names the condition by what it says, because [[Local smoothness increasing with the gradient norm]] is the other form of the same idea.
- The condition is strictly weaker than [[Lipschitz gradient of the training objective]]: a polynomial of degree at least three, such as $x^3$, meets it and has no global Lipschitz gradient (Lemma 2 of the source).
- The source also gives a local form of the condition, in which the bound is required only on a neighbourhood of the sublevel set of the initialization, and proves that gradient descent and clipped gradient descent decrease the objective there (Section 3).
- [[Local smoothness increasing with the gradient norm]] is the form that [[koloskova2023revisiting]] states for its results; the two conditions bound different quantities, and neither note claims that one implies the other.
