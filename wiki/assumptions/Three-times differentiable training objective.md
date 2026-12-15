---
type: assumption
summary: The training objective is three-times differentiable in the parameters, as the central flow derivations assume.
axis: objective
source: "[[cohen2025understanding]]"
locator: "Appendix A.1.1"
implies: ["[[The training objective is twice continuously differentiable]]"]
review: draft
---

The training objective $\mathcal{L}$ is three-times differentiable in the parameters $\theta$ on the parameter space. The gradient and the Hessian $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ are then differentiable, and the third derivative of the objective exists.

```quote
We use $L(w)$ to denote the training objective, a function of weights $w\in\mathbb{R}^{d}$. We will assume that $L$ is three-times differentiable. We will frequently use $H(w)$ as a shorthand for $\nabla^{2}L(w)$, the Hessian matrix at $w$.
```

## Remarks

- The source writes the objective as `L(w)` and the parameters as `w`; the wiki writes $\mathcal{L}$ and $\theta$.
- The condition is stronger than [[The training objective is twice continuously differentiable]], which it implies.
