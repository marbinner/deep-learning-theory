---
type: definition
aliases: [Stationary point, Critical points]
kind: property
summary: A parameter vector at which the gradient of the training objective vanishes, so that one step of gradient descent leaves it where it is.
axis: objective
source: "[[panageas2016gradient]]"
locator: "Section 2, Definition 1"
review: draft
---

A parameter vector $\theta^\star \in \mathbb{R}^p$ is a **critical point** of the training objective $\mathcal{L}$ when its gradient vanishes there,

$$\nabla_\theta \mathcal{L}(\theta^\star) = 0 ,$$

and the set of them is the set of all $\theta$ with a vanishing gradient, which can be uncountable: a loss with a symmetry has a whole manifold of them. A critical point is **isolated** when some neighbourhood of it contains no other one; otherwise the critical points are non-isolated. The source notes that a set of critical points all of them isolated is countable or finite, and separately that the set of critical points of a cost function can be uncountable; it draws no implication from one case to the other. Every local minimizer of $\mathcal{L}$ is a critical point, and the two need not be equal: a critical point can also be a saddle, a local maximum, or neither.
```quote
A point $\mathbf{x}^{*}$ is a critical point of $f$ if $\nabla f(\mathbf{x}^{*})=\mathbf{0}$. We denote by $C=\{\mathbf{x}:\nabla f(\mathbf{x})=\mathbf{0}\}$ the set of critical points (can be uncountably many). [...] A critical point $\mathbf{x}^{*}$ is isolated if there is a neighborhood $U$ around $\mathbf{x}^{*}$ and $\mathbf{x}^{*}$ is the only critical point in $U$.
```

## Remarks

- The source writes the objective `f`, the parameter vector `x` and the set of critical points with a letter `C` of its own; the wiki writes $\mathcal{L}$ and $\theta$, and leaves the set without a letter, since no statement here needs to name it. The number of parameters, written `N` in the source, is $p$ in this wiki.
- One step of [[Gradient descent (definition)|gradient descent]] and one instant of [[Gradient flow (definition)|gradient flow]] leave a critical point where it is, so every result about what an optimizer converges to is a statement about the critical points and which of them the iteration can reach.
- A critical point whose Hessian is not singular is one of the four types [[dauphin2014identifying]] lists in its Appendix A: a local minimum, a local maximum, a min-max saddle, or, when the Hessian is singular, a degenerate critical point that can be a saddle or a connected set of equivalent points. The [[Index of a critical point|index]] tells the first three apart.
- A network with a scale or a permutation symmetry has a whole family of equivalent critical points, so its critical points are non-isolated by construction; [[Symmetries of the loss landscape]] is what those families are.