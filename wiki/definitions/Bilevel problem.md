---
type: definition
kind: object
summary: An optimization problem in which the outer objective is evaluated at the solution of a second, inner optimization problem that depends on the outer variables.
source: "[[grazzi2020iteration]]"
locator: "Section 2, problem (1)"
review: draft
---

A **bilevel problem** minimizes an upper-level (outer) objective that depends on the solution of a lower-level (inner) problem:

$$\min_{\nu \in \mathcal{U}} f(\nu) := E(v(\nu), \nu) \quad \text{subject to} \quad v(\nu) = \Phi(v(\nu), \nu),$$

where $\nu$ ranges over a closed convex set $\mathcal{U}$ of outer variables, $v$ is the inner solution determined by $\nu$ through the fixed-point equation $v = \Phi(v, \nu)$, and $E$ and $\Phi$ are continuously differentiable. The inner solution $v(\nu)$ is assumed unique but is in general not available in closed form, so the objective $f$ can only be evaluated approximately. The prototypical machine-learning case takes the inner problem to be the minimization of a loss, $v(\nu) = \arg\min_z r(z, \nu)$; hyperparameter optimization and meta-learning are instances.

> [!notation]
> - $\nu$ — the outer (upper-level) variable: the hyperparameters or meta-parameters being optimized. The sources write it $\lambda$; this note writes $\nu$ because the wiki reserves $\lambda$ for a penalty strength.
> - $v$ — the inner (lower-level) variable: the model parameters fitted at the given $\nu$; $v(\nu)$ is the inner solution as a function of $\nu$. The sources write it $w$ or $x$; this note writes $v$ because the wiki reserves $w$ for the weight vector of one unit.
> - $\mathcal{U}$ — the set the outer variable ranges over, a closed convex subset of $\mathbb{R}^{n}$; the source writes it with the capital letter `Lambda`.
> - $E$ — the outer objective, evaluated at the inner solution and on $\nu$.
> - $\Phi$ — the lower-level update map whose fixed point is the inner solution.
> - $r$ — the inner loss, when the lower level is a minimization; $z$ is its variable. The source writes it $\ell$, which the wiki reserves for the loss on one example.
> - $z$ — the variable of the inner loss $r$ in the minimization form; a vector in $\mathbb{R}^{d}$.

```quote
In this work, we consider the following bilevel problem. [...] $\min_{\lambda\in\Lambda}f(\lambda):=E(w(\lambda),\lambda)$ [...] $\text{subject to }w(\lambda)=\Phi(w(\lambda),\lambda),$ where $\Lambda$ is a closed convex subset of $\mathbb{R}^{n}$ and $E\colon\mathbb{R}^{d}\times\Lambda\to\mathbb{R}$ and $\Phi\colon\mathbb{R}^{d}\times\Lambda\rightarrow\mathbb{R}^{d}$ are continuously differentiable functions. We assume that the lower-level problem in (1) (which is a fixed point-equation) admits a unique solution. However, in general, explicitly computing such solution is either impossible or expensive. [...] A prototypical example of the bilevel problem (1) is [...] $\text{subject to }w(\lambda)={\rm arg}\min_{u\in\mathbb{R}^{d}}\ell(u,\lambda),$ where $\ell\colon\mathbb{R}^{d}\times\Lambda\to\mathbb{R}$ is a loss function, twice continuously differentiable and strictly convex w.r.t. the first variable.
```

## Remarks

- The same problem appears with the inner objective written `g` and the outer objective evaluated at the inner solution in [[ji2021bilevel]], and with the inner cost written `h` and a validation loss in [[pedregosa2016hyperparameter]]; the forms are the same object with different letters, each source writing its own notation.
- Equilibrium models, such as the [[Deep equilibrium model]], are instances whose inner equation is a fixed point of learnable dynamics rather than a minimization of a loss; the fixed-point form above covers them without change.
- The outer objective $f(\nu) = E(v(\nu), \nu)$ is a composition with an implicitly defined map, which is why its gradient — the [[Hypergradient]] — needs the derivative of the solution map.