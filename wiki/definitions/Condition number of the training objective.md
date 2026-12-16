---
type: definition
kind: quantity
aliases: [Condition number of the objective, Curvature ratio]
summary: The ratio of the largest to the smallest eigenvalue of the Hessian of the training objective when the Hessian is positive definite.
source: "[[rotaru2024exact]]"
locator: "Section 1.1"
review: draft
---

For a twice continuously differentiable training objective $\mathcal{L}$ with Hessian $H = \nabla_\theta^2 \mathcal{L}(\theta)$ at the parameters $\theta$, the **condition number of the training objective** at $\theta$ is the ratio of the largest to the smallest eigenvalue of the Hessian,

$$\kappa = \frac{\lambda_{\max}(H)}{\lambda_{\min}(H)} ,$$

when every eigenvalue of $H$ is positive. It is at least $1$ and equals $1$ when the objective has the same curvature in every direction.

```quote
We sometimes represent the curvature ratio $\kappa{}\coloneqq{}\frac{\mu}{L}\in(-\infty,1)$, which, if $\mu\geq 0$, signifies the inverse condition number.
```

> [!notation]
> - $\kappa$ — the condition number of the training objective: the ratio of the largest eigenvalue of its Hessian to the smallest when the Hessian is positive definite.

## Remarks

- The source of the quoted passage writes the **inverse** condition number as the curvature ratio `μ/L`, where the eigenvalues of the Hessian lie in `[μ, L]`; this note writes the condition number itself, `L/μ`, as $\kappa$. For an objective with the curvature bounds of [[Bounded curvature of the training objective]] and positive lower bound, the condition number is the upper bound divided by the lower bound.
- The definition is for a Hessian whose eigenvalues are all positive. At a saddle or on the boundary of a region of negative curvature the ratio is not defined, and the [[Sharpness (definition)|sharpness]] and the [[Hessian spectrum]] describe the curvature instead; the review of [[bottou2018optimization]] writes the condition number as `L/c` for a strongly convex objective with strong convexity parameter `c` and Lipschitz constant `L` (Section 4.5 and Section 7.1).
- At a minimum of a neural network the smallest curvature can be near zero and the largest can be isolated far above the bulk: [[The Hessian at a minimum is ill-conditioned]] records the case in which almost every eigenvalue is below the top one divided by a power of the parameter count.
