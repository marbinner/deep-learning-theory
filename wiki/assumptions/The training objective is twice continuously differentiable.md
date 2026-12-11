---
type: assumption
summary: The training objective has continuous second derivatives, so its Hessian varies continuously along a line segment and the mean value theorem applies to it.
axis: objective
source: "[[litman2026origin]]"
locator: "Theorem 4.1"
review: draft
---

The training objective $\mathcal{L}$ is twice continuously differentiable on the parameter space. Its Hessian $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ is then a continuous function of the parameters, so along a line segment it is bounded, and the fundamental theorem of calculus and the mean value theorem apply to the gradient and to the objective.

```quote
Let $L:\mathbb{R}^{d}\to\mathbb{R}$ be $C^{2}$ and bounded below by
$L_{\inf}\triangleq\inf_{w}L(w)>-\infty$.
Run gradient descent $w_{k+1}=w_{k}-\eta\nabla L(w_{k})$ with step size $\eta>0$.
```

## Remarks

- The source states this condition together with the lower bound on the loss at the start of Theorem 4.1; the two are separate conditions and this note is only the differentiability.
- The condition is local to the segment between two iterates: it is what makes the step-averaged Hessians of [[The weighted curvature of gradient descent concentrates at two over the step size]] well defined.
- It excludes a rectified linear activation without smoothing, as the source says in its limitations.
