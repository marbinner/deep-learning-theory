---
type: definition
kind: procedure
summary: The second-order iteration that solves the Newton system, the Hessian times the step equal to the negative gradient, and moves the parameters along that step.
axis: algorithm
source: "[[bottou2018optimization]]"
locator: "Section 6, Equation (6.4)"
review: draft
---

**Newton's method** minimizes a twice continuously differentiable training objective $\mathcal{L}$ by the iteration

$$\theta_{t+1} = \theta_t + \eta \, s_t, \qquad H(\theta_t) \, s_t = -\nabla_\theta \mathcal{L}(\theta_t),$$

where $H(\theta_t) = \nabla_\theta^2 \mathcal{L}(\theta_t)$ is the Hessian at the current parameters, $\eta > 0$ is a step size and $s_t$ is the solution of the Newton system. With $\eta = 1$ the step is the Newton step; when the Hessian is not positive definite the step need not be a descent direction, and a practical method replaces the matrix with a positive semidefinite approximation or solves the system only approximately (Section 6.1).

```quote
When minimizing a twice-continuously differentiable $F$, a Newton iteration is

$\displaystyle w_{k+1}$
$\displaystyle\leftarrow w_{k}+\alpha_{k}s_{k},$

(6.4a)

$\displaystyle\text{where}\ s_{k}\ \mbox{satisfies}\ \nabla^{2}F(w_{k})s_{k}$
$\displaystyle=-\nabla F(w_{k}).$

(6.4b)
```

> [!notation]
> - $s$ — the Newton step: the vector that solves the Newton system at the current parameters.

## Remarks

- The source writes the objective as `F`, the parameters as `w`, the step size as `\alpha` and the Newton step as `s_k`. The wiki writes $\mathcal{L}$, $\theta$, $\eta$ and $s_t$.
- The iteration in the source includes a line search or another choice of step size $\eta$, so the definition is the direction, not a particular global method.
- Newton's method is defined for a deterministic objective; its stochastic counterpart uses a sampled gradient and a sampled or approximate Hessian, and is not this definition.