---
type: assumption
aliases: [Strong convexity]
summary: The training objective lies above a quadratic around every point, with curvature bounded below by a positive constant.
axis: objective
source: "[[rotaru2024exact]]"
locator: "Section 1.1, Definition 1.1"
implies: ["[[Polyak-Lojasiewicz condition (definition)]]"]
review: draft
---

The training objective $\mathcal{L}$ is **strongly convex** with parameter $\mu > 0$: for all $\theta, \theta'$,

$$\mathcal{L}(\theta') \ge \mathcal{L}(\theta) + \nabla_\theta \mathcal{L}(\theta)^\top (\theta' - \theta) + \frac{\mu}{2} \lVert \theta' - \theta \rVert^2 ,$$

so that, when it is twice continuously differentiable, every eigenvalue of its Hessian is at least $\mu$. The minimizer is then unique.

```quote
Let $L\in(0,\infty)$ and $\mu\in(-\infty,L)$. Then a function $f\colon\mathbb{R}^{d}\rightarrow\mathbb{R}$ belongs to the class of functions $\mathcal{F}_{\mu,L}$ if it has: [...] upper curvature $L$, i.e., $\tfrac{L}{2}\|\cdot\|^{2}-f$ is convex; [...] lower curvature $\mu$, i.e., $f-\tfrac{\mu}{2}\|\cdot\|^{2}$ is convex. [...] Depending on the sign of $\mu$, $f$ is categorized as: (i) weakly convex (or hypoconvex) for $\mu<0$, (ii) convex for $\mu=0$ or (iii) strongly convex for $\mu>0$.
```

> [!notation]
> - $\mu$ — the lower bound on the curvature of the objective, positive when it is strongly convex.

## Remarks

- The source states strong convexity as one case of the classification of the functions with curvature in an interval $[\mu, L]$, and writes it `f` with the bounds $\mu$ and $L$; the wiki writes $\mathcal{L}$ and declares $\mu$ here. $L$ is also the depth of a network in this wiki, so a page that uses both says which it means.
- The ratio $\mu / L$ is the inverse condition number when $\mu \ge 0$; the source of the classification writes it `κ`. The wiki does not give it a letter of its own, so a statement that uses it writes the ratio.
- A least squares objective has $\mu = \lambda_{\min}(X^\top X) / n$ up to the factor in front of the square: it is strongly convex exactly when the design matrix has full column rank, so it is not strongly convex in the overparameterized regime that [[Linear regression]] studies.
- The condition is about the objective as a function of the parameters, whatever data and network it comes from. A training objective of a network is rarely convex, and [[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]] is proved without it.