---
type: assumption
aliases: [Bounded, gradient Lipschitz and Hessian Lipschitz objective]
summary: The training objective has a bounded value, a Lipschitz gradient and a Lipschitz Hessian, the three smoothness constants the guarantee for perturbed gradient descent is stated in.
axis: objective
source: "[[du2017gradient]]"
locator: "Section 2, Definitions 2.1 to 2.3"
review: draft
---

The training objective $\mathcal{L}$ on $\mathbb{R}^p$ has a value bounded by a constant, a gradient that is Lipschitz with a constant, and a Hessian that is Lipschitz with a constant $\rho$:

$$|\mathcal{L}(\theta)| \le B_0, \qquad \lVert \nabla_\theta \mathcal{L}(\theta) - \nabla_\theta \mathcal{L}(\theta') \rVert \le \ell_0 \, \lVert \theta - \theta' \rVert, \qquad \lVert H(\theta) - H(\theta') \rVert \le \rho \, \lVert \theta - \theta' \rVert$$

for every $\theta, \theta'$, with $\lVert \cdot \rVert$ the Euclidean norm of a vector and the operator norm of a matrix. A bound on the Hessian alone, as [[The Hessian at the critical points is bounded in operator norm]] assumes, is the same as the second of the three; the third bounds how fast the curvature changes, and the first bounds the value.

```quote
A differentiable function $f(\cdot)$ is $\ell$-gradient Lipschitz if for any $\mathbf{x},\mathbf{y}\in\mathbb{R}^{d}$: [...] A twice-differentiable function $f(\cdot)$ is $\rho$-Hessian Lipschitz if for any $\mathbf{x},\mathbf{y}\in\mathbb{R}^{d}$:
```

> [!notation]
> - $B_0$ — the bound on the value of the objective.
> - $\ell_0$ — the constant of the Lipschitz gradient of the objective.
> - $\rho$ — the constant of the Lipschitz Hessian of the objective: how fast the curvature changes with the parameters.

## Remarks

- The source writes the objective `f`, the parameters with `d` of them, the bound on the value `B`, the constant of the Lipschitz gradient `ℓ` and the constant of the Lipschitz Hessian `ρ`. The wiki writes $\mathcal{L}$, $p$ and $\rho$, and gives the other two a subscript, since `$B$` is the batch size and `$\ell$` the loss on one example elsewhere in this wiki; a statement that uses both meanings of a letter says which it means.
- The three constants are what the polynomial-time guarantee for [[Negative-curvature descent method|perturbed gradient descent]] is stated in, and what [[Gradient descent takes exponential time to escape a chain of strict saddles]] takes to be at most polynomial in $p$: that lower bound is stated for constants at most polynomial in $p$, which is what the source notes keeps it from contradicting the polynomial-time guarantee of [[Negative-curvature descent method]].
- A network objective is a sum of terms, one per training example; whether its three constants are bounded independently of the dimension is a question the source's own examples answer differently, and a result that uses this condition says which.