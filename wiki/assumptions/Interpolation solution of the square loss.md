---
type: assumption
summary: The quotient model fits every training example exactly, and the training objective is the empirical square loss on the quotient manifold.
axis: objective
source: "[[miyagawa2026symmetry]]"
locator: "Section 3"
review: draft
---

For a quotient model $\bar f_{[\theta]}$ on the quotient manifold $\mathcal{M}$ and training data $\{(x_i, y_i)\}_{i=1}^n$, the empirical loss is the square loss

$$\bar L([\theta]) = \frac{1}{2n}\sum_{i=1}^n \bigl(\bar f_{[\theta]}(x_i) - y_i\bigr)^2.$$

A point $[\theta_\star] \in \mathcal{M}$ is an **interpolation solution** if it attains zero loss on every training example,

$$\bar f_{[\theta_\star]}(x_i) = y_i \qquad \text{for all } i = 1, \dots, n.$$

> [!notation]
> - $\mathcal{M}$ — the quotient manifold of parameter classes.
> - $\bar f_{[\theta]}$ — the quotient model: the model evaluated at any representative of the class $[\theta]$.
> - $\bar L$ — the empirical square loss on the quotient manifold.
> - $[\theta_\star]$ — an interpolation solution, a point of the quotient manifold.

```quote
Given training data $\{(x_{i},y_{i})\}_{i=1}^{n}$, define the empirical square loss on the quotient by
$\bar{L}([\theta]):=\frac{1}{2n}\sum_{i=1}^{n}(\bar{f}_{[\theta]}(x_{i})-y_{i})^{2}.$
A point $[\theta_{\star}]\in\mathcal{M}$ is called an interpolation solution if
$\bar{f}_{[\theta_{\star}]}(x_{i})=y_{i}$
for all $i=1,\dots,n$.
```

## Remarks

- The source uses the interpolation condition to remove the residual-dependent second-derivative term from the Hessian of the square loss; without it the quotient Hessian trace has an additional curvature term (Section 3).
- The source states that the exact identity of Proposition 1 is for the square loss, and that cross-entropy introduces a curvature-residual term that breaks it (Section 6).
