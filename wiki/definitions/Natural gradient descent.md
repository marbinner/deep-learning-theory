---
type: definition
kind: procedure
summary: Gradient descent with the gradient premultiplied by the inverse of the Fisher information matrix, so that the step is a steepest descent in the space of model distributions.
aliases: [NGD]
axis: algorithm
source: "[[bottou2018optimization]]"
locator: "Section 6.4, Equation (6.24)"
review: draft
---

**Natural gradient descent** minimizes a training objective $\mathcal{L}$ by the iteration

$$\theta_{t+1} = \theta_t - \eta \, F(\theta_t)^{-1} \nabla_\theta \mathcal{L}(\theta_t),$$

where $F(\theta_t)$ is the [[Fisher information matrix]] of the model at the current parameters and $\eta > 0$ is a step size. The step is the direction of steepest descent of the objective when distance between models is measured by the Kullback–Leibler divergence rather than by the Euclidean distance between parameter vectors: the inverse Fisher preconditions the gradient in place of the identity, while the scalar learning rate $\eta$ still sets the step length.

```quote
The customary derivation of the natural gradient algorithm handles the constraint in (6.23) using a Lagrangian formulation with Lagrange multiplier $1/\alpha_{k}$. In addition, since $\eta_{k}$ is assumed small, it replaces $F(w)$ in (6.23) by the first-order approximation $F(w_{k})+\nabla F(w_{k})^{T}(w-w_{k})$. These two choices lead to the expression

$$w_{k+1}=\mathop{\argmin}_{w\in{\cal W}}\ \nabla F(w_{k})^{T}(w-w_{k})+\frac{1}{2\alpha_{k}}(w-w_{k})^{T}G(w_{k})(w-w_{k}),$$

the optimization of the right-hand side of which leads to the natural gradient iteration

$$w_{k+1}=w_{k}-\alpha_{k}G^{-1}(w_{k})\nabla F(w_{k}).$$

(6.24)
```

## Remarks

- The source writes the objective as `F`, the parameters as `w`, the step size as `\alpha` and the Fisher matrix as `G`. The wiki writes $\mathcal{L}$, $\theta$, $\eta$ and $F$.
- The source derives the update for a family of densities over the inputs; the definition above reads the same construction for the conditional model of the Fisher note.
- The source gives a stochastic version in which the gradient is replaced by a stochastic gradient estimate and the Fisher is estimated on a subset of the training examples.
- Natural gradient descent is a preconditioned gradient method; [[Preconditioned stochastic gradient descent]] is the same update with a general positive-definite preconditioner.