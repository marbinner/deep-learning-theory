---
type: definition
kind: quantity
summary: The gradient of the outer objective of a bilevel problem with respect to the outer variables, taken through the solution of the inner problem.
source: "[[grazzi2020iteration]]"
locator: "Section 2, equations (4)–(5)"
review: draft
---

The **hypergradient** of a [[Bilevel problem]] is the gradient $\nabla f(\nu)$ of the outer objective $f(\nu) = E(v(\nu), \nu)$ with respect to the outer variable $\nu$, where the dependence on $\nu$ runs both directly and through the inner solution $v(\nu)$. When the fixed-point equation $v = \Phi(v, \nu)$ has a unique solution and $I - \partial_1 \Phi(v(\nu), \nu)$ is invertible, the implicit function theorem gives

$$v'(\nu) = (I - \partial_1 \Phi(v(\nu), \nu))^{-1}\, \partial_2 \Phi(v(\nu), \nu), \qquad \nabla f(\nu) = \nabla_2 E(v(\nu), \nu) + v'(\nu)^\top \nabla_1 E(v(\nu), \nu),$$

so the hypergradient needs the derivative of the solution map $v(\cdot)$, which the inner problem only defines implicitly. In the minimization form, with $v(\nu) = \arg\min_z r(z, \nu)$, it reads $v'(\nu) = -\nabla_1^2 r(v(\nu), \nu)^{-1}\, \nabla_{21}^2 r(v(\nu), \nu)$. The symbols $\nu$, $v$, $\mathcal{U}$, $E$, $\Phi$ and $r$ are those of [[Bilevel problem]], which the sources write with the letters `lambda`, `w`, `Lambda`, `E`, `Phi` and `ell`.

```quote
A direct consequence of Assumption A1-2 and of the implicit function theorem is that $w(\cdot)$ and $f(\cdot)$ are differentiable on $\Lambda$. Specifically, for every $\lambda\in\Lambda$, it holds that [...] $w^{\prime}(\lambda) = (I-\partial_{1}\Phi(w(\lambda),\lambda))^{-1}\partial_{2}\Phi(w(\lambda),\lambda)$ [...] $\nabla{f}(\lambda) = \nabla_{2}E(w(\lambda),\lambda)+w^{\prime}(\lambda)^{\top}\nabla_{1}E(w(\lambda),\lambda).$ [...] In the special case of problem (2), equation (4) reduces (see Corollary A.1) to $w^{\prime}(\lambda)=-\nabla^{2}_{1}\ell(w(\lambda),\lambda)^{-1}\nabla_{21}^{2}\ell(w(\lambda),\lambda).$
```

## Remarks

- Two families of algorithms approximate the hypergradient without solving for $v(\nu)$ exactly: iterative differentiation ([[The iterative-differentiation hypergradient converges geometrically in the contraction constant]]) differentiates the inner iterates, and approximate implicit differentiation ([[The approximate-implicit-differentiation hypergradient error follows the two solver rates]]) solves the implicit equation for $\nabla f$ approximately.
- In hyperparameter optimization the outer variable is the hyperparameters and the outer objective is a validation loss; in meta-learning it is the parameters of an embedding model shared by all tasks, the inner loop adapting task-specific parameters to one task, and the outer objective the post-adaptation loss on the tasks.
- The same inverse-Jacobian factor $(I - \partial_1 \Phi)^{-1}$ appears in the gradient of a [[Deep equilibrium model]] by implicit differentiation; there the fixed point is in the hidden state, here in the inner solution.