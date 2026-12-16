---
type: result
summary: For the self-loss on a removed group under a regularized convex objective, the first-order estimate lies below the one-step Newton approximation and, up to third-order terms, below the actual effect.
rigor: proved
kind: proposition
provenance: published
source: "[[koh2019accuracy]]"
locator: "Section 4.3, Proposition 3"
assumes: ["[[Convex twice differentiable loss with Lipschitz Hessian]]", "[[Measurement function with bounded gradient and third derivative]]", "[[Exact minimizer of the training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Effect of removing a group of training examples]]", "[[The error of a group influence estimate splits into a Newton error and a curvature term]]"]
quantity: ["[[Effect of removing a group of training examples]]"]
about: ["[[Influence functions and data attribution]]"]
review: draft
---

Use the setting and notation of [[The error of a group influence estimate splits into a Newton error and a curvature term]]. Let the scalar measurement be the self-loss on the removed group,

$$s(\theta)=\sum_{i\in J}\ell\bigl(f(x_i;\theta),y_i\bigr),$$

that is $C_f$-Lipschitz and has a bounded third derivative ([[Measurement function with bounded gradient and third derivative]]), and let $q_J(u)=s(\hat\theta_J(u))$ be that self-loss as a function of the fraction $u$ of the group's weight removed. Write $\rho$ for the largest eigenvalue of the average Hessian of the unregularized loss at $\hat\theta$, divided by the penalty strength $\lambda$. Then

$$q_J'(0)+E_J\le q_J^{\mathrm{Nt}}\le \left(1+\frac{3}{2}\rho+\frac{1}{2}\rho^2\right)q_J'(0)+E_J,$$

where $q_J^{\mathrm{Nt}}$ and $E_J$ are the one-step Newton approximation and the remainder of [[The error of a group influence estimate splits into a Newton error and a curvature term|the Newton-influence error]]. Thus the first-order estimate underestimates the one-step Newton approximation up to the remainder $E_J$; including the Newton–actual error of Proposition 1, which is also $O(1/\lambda^3)$, it underestimates the actual effect up to $O(1/\lambda^3)$ terms.

```quote
Under the assumptions of Proposition 2, the influence on the self-loss obeys

$\displaystyle\mathcal{I}_{f}(w)+\mathrm{Err}_{f,3}(w)$
$\displaystyle\leq\mathcal{I}^{\mathrm{Nt}}_{f}(w)\leq\left(1+\frac{3\sigma_{\mathrm{max}}}{2\lambda}+\frac{\sigma_{\mathrm{max}}^{2}}{2\lambda^{2}}\right)\mathcal{I}_{f}(w)+\mathrm{Err}_{f,3}(w).$
```

> [!notation]
> - $\rho$ — the largest eigenvalue of the average Hessian of the unregularized loss at the fitted parameters, divided by the penalty strength $\lambda$.

## Proof

The source proves the inequality in Appendix E.5 from the expression for the Newton-influence error and the positivity of the self-loss and its influence.

## Remarks

- The source writes the factor as $1+3\sigma_{\max}/(2\lambda)+\sigma_{\max}^2/(2\lambda^2)$ with $\lambda$ on its sum-of-losses scale; here the factor uses the ratio $\rho$ of the largest unregularized Hessian eigenvalue to this note's penalty strength, which is invariant under the rescaling of the objective.
- The paper's discussion reads the inequality as a cone constraint between predicted and actual effects and notes that as $\lambda$ grows the cone shrinks and the remainder decays as $O(1/\lambda^3)$ (Section 4.3).
