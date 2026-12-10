---
type: definition
kind: object
summary: A model of a training run in which the objective is a quadratic function of the parameters, the second-order Taylor expansion of a network's loss at a point.
axis: objective
source: "[[cohen2021gradient]]"
locator: "Section 2"
review: draft
---

A **quadratic model of training** is a model of a training run in which the training objective is a quadratic function of the parameters,

$$\mathcal{L}(\theta)=\frac{1}{2}\theta^\top A\theta+r^\top\theta+c,$$

with $A$ a symmetric matrix, $r$ a vector and $c$ a scalar. For a network whose objective is $\mathcal{L}$, it is the second-order Taylor expansion of $\mathcal{L}$ around a point $\theta'$ of parameter space, with $\theta$ measured from $\theta'$ and $A$ the Hessian of $\mathcal{L}$ there. The gradient is then affine in the parameters, $\nabla_\theta\mathcal{L}(\theta)=A\theta+r$, and the Hessian is the same at every point.

```quote
Neural network training objectives are not globally quadratic. However, the second-order Taylor approximation around any point $\mathbf{x}_{0}$ in parameter space is a quadratic function whose “$\mathbf{A}$” matrix is the Hessian at $\mathbf{x}_{0}$. If any eigenvalue of this Hessian exceeds $2/\eta$, gradient descent with step size $\eta$ would diverge if run on this quadratic function — the iterates would oscillate with exponentially increasing magnitude along the corresponding eigenvector.
```

> [!notation]
> - $A$ — the Hessian of the quadratic objective, a symmetric matrix.
> - $r$ — the linear term of the quadratic objective.
> - $c$ — the constant term of the quadratic objective.

## Remarks

- The source writes the parameters as `x`, the Hessian as `A` and the linear term as `b`; this page uses the wiki's $\theta$ for the parameters and $r$ for the linear term, to keep $b$ for a bias.
- The expansion is local. A network objective is not quadratic, and the model is a statement about the second-order approximation at one point, not about the objective as a whole ([[cohen2021gradient]], Section 2).
- [[meterez2026defense]] use a variant in which $A$ is the Gauss-Newton matrix of the linearized network rather than the Hessian of the loss, so that $A$ is positive semidefinite and the model is convex; they call the resulting objective `quad`.
