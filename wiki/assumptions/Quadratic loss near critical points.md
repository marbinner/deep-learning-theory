---
type: assumption
summary: "Near a critical point the training objective is approximated by its second-order Taylor polynomial, with its gradient and Hessian there."
axis: objective
source: "[[xie2021diffusion]]"
locator: "Section 3, Assumption 1"
review: draft
---

Around a critical point $\theta^\star$ of the training objective $\mathcal{L}$, the objective is approximated by its second-order Taylor polynomial

$$\mathcal{L}(\theta) \approx \mathcal{L}(\theta^\star) + \nabla_\theta \mathcal{L}(\theta^\star)^\top (\theta-\theta^\star) + \frac{1}{2}(\theta-\theta^\star)^\top H(\theta^\star)(\theta-\theta^\star),$$

where $H(\theta^\star)$ is the Hessian at the critical point. At a critical point the gradient term vanishes.

```quote
#### Assumption 1 (The Second Order Taylor Approximation) .

The loss function around critical points $\theta^{\star}$ can be approximately written as

$$L(\theta)=L(\theta^{\star})+g(\theta^{\star})(\theta-\theta^{\star})+\frac{1}{2}(\theta-\theta^{\star})^{\top}H(\theta^{\star})(\theta-\theta^{\star}).$$
```

## Remarks

- The source writes the objective as `L` and its gradient row as `g(\theta^\star)`; the note uses the wiki's $\mathcal{L}$, $\nabla_\theta$, and $H$.
- This condition applies around both minima and saddle points, unlike [[Quadratic loss near a minimum]], which describes only a positive-definite quadratic bowl at a minimum.
