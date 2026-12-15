---
type: paper
title: "Fast Convergence of Stochastic Gradient Descent under a Strong Growth Condition"
authors: ["Mark Schmidt", "Nicolas Le Roux"]
year: 2013
venue: "arXiv preprint"
arxiv: "1308.6370"
summary: Shows that when every per-example gradient norm is bounded by a constant times the full gradient norm, constant-step-size SGD matches full gradient descent's linear rate on strongly convex objectives and inverse-step rate on convex ones.
review: draft
---

## What it shows

- States the pointwise strong growth condition for a finite average $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n}\ell_i(\theta)$: $\max_i \lVert \nabla_\theta \ell_i(\theta) \rVert \le \kappa \lVert \nabla_\theta \mathcal{L}(\theta) \rVert$ for all $\theta$ and one constant $\kappa$. It requires every minimizer of the average to be stationary for every term and, on a nonlinear least-squares problem, requires that all residuals be zero at the solution (Section 2, Eq. (5)).
- Shows that the squared error of the stochastic gradient is at most $\kappa^2 - 1$ times the squared norm of the full gradient, and that a constant step size $\alpha$ with $0 < \alpha < 2/(U\kappa^2)$ makes the objective decrease in expectation (Sections 3 and 5, Eqs. (10), (12) and (13)).
- Proves that for a strongly convex objective with a $U$-Lipschitz gradient, the expected excess loss of constant-step-size SGD falls geometrically, with factor $1 - \mu/(U\kappa^2)$ at step size $1/(U\kappa^2)$; as $\kappa$ approaches one this approaches the deterministic rate $(1 - \mu/U)^k$ (Section 6).
- Proves that for a convex objective with a $U$-Lipschitz gradient and a minimizer, constant-step-size SGD at $\alpha = 1/(U\kappa^2)$ reaches an expected excess loss of order $1/k$, with an explicit bound in $\mathcal{L}(\theta_0) - \mathcal{L}(\theta^\star)$, $\lVert \theta_0 - \theta^\star \rVert^2$, $U$, $\kappa$ and $k$ (Section 7).

> [!notation]
> - $\kappa$ — the constant of the pointwise strong growth condition: the bound on a per-example gradient norm relative to the full gradient norm. The source writes it `B`.
> - $U$ — the upper bound on the curvature of the objective, the constant of its Lipschitz gradient. The source writes it `L`.
> - $\mu$ — the strong-convexity constant of the objective.
> - $\alpha$ — the constant step size of stochastic gradient descent. The source writes it `\alpha_k` when it varies.

## Limits

- The condition is a strong one: the paper says it is not satisfied in most applications, because it requires every per-example gradient to vanish at any minimizer of the average (Section 2).
- The convergence statements are in expectation, for a single uniformly sampled example at each step, with a constant step size that depends on the unknown constants $U$ and $\kappa$; the convex rate assumes that a minimizer exists.
- The paper is an arXiv preprint and reports no experiments.
