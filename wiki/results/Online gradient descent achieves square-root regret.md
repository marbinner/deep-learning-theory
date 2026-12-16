---
type: result
summary: "Online gradient descent with step sizes D over G times the square root of t has regret at most three halves G D times the square root of T on a bounded convex feasible set with convex G-Lipschitz losses."
rigor: proved
kind: theorem
provenance: published
source: "[[hazan2019introduction]]"
locator: "Theorem 3.1"
assumes: ["[[Online gradient descent]]", "[[Convex loss in the parameters]]", "[[Bounded convex feasible set]]", "[[Bounded subgradients of the online losses]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]"]
shows: []
quantity: ["[[Regret of an online optimizer]]"]
about: ["[[Online learning and regret]]"]
review: draft
---

On an [[Online convex optimization]] problem whose feasible set has diameter $D$ ([[Bounded convex feasible set]]), whose losses are convex in the parameters ([[Convex loss in the parameters]]) and have gradients bounded in norm by $G$ ([[Bounded subgradients of the online losses]]), run [[Online gradient descent]] with step sizes $\eta_t = D/(G\sqrt{t})$. Then for every $T \ge 1$ its [[Regret of an online optimizer|regret]] obeys

$$\mathcal{R}_T = \sum_{t=1,\dots,T} \ell_t(\theta_t) - \min_{\theta \in \mathcal{C}} \sum_{t=1,\dots,T} \ell_t(\theta) \le \frac{3}{2} G D \sqrt{T} .$$

```quote
#### Theorem 3.1 .

Online gradient descent with step sizes $\{\eta_{t}=\frac{D}{G\sqrt{t}},\ t\in[T]\}$ guarantees the following for all $T\geq 1$:

$$\mathrm{{Regret}}_{T}=\sum_{t=1}^{T}f_{t}(\mathbf{x}_{t})-\min_{\mathbf{x}^{\star}\in\mathcal{K}}\sum_{t=1}^{T}f_{t}(\mathbf{x}^{\star})\ \leq\frac{3}{2}{GD}\sqrt{T}.$$
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $D$ — the diameter of the feasible set: an upper bound on the distance between any two of its points.
> - $G$ — the bound on the norm of the gradient or subgradient of every online loss.
> - $g_t$ — a gradient or subgradient of the loss $\ell_t$ at the current point.

## Proof

The source proves the theorem in Section 3.1. Convexity gives $\ell_t(\theta_t) - \ell_t(\theta^\star) \le g_t^\top(\theta_t - \theta^\star)$ for a best fixed point $\theta^\star$; the projection inequality bounds the squared distance to $\theta^\star$ after each step, and summing the resulting inequality with $\eta_t = D/(G\sqrt{t})$ gives the right side using $\sum_{t=1,\dots,T} t^{-1/2} \le 2\sqrt{T}$.

## Remarks

- The theorem holds for every $T \ge 1$, so the average regret $\mathcal{R}_T/T$ is at most $(3/2)GD/\sqrt{T}$ and tends to zero as $T$ grows.
- The step size uses the step index $t$, the diameter $D$ and the gradient bound $G$; it does not use the horizon $T$. The source states the theorem for gradients of convex costs on a convex set `\mathcal{K}`; the same averaging of subgradients extends it to non-differentiable convex losses, as in the source's setup of Chapter 2.
- The dependence on $T$ is optimal up to constants: [[Online convex optimization needs square-root regret in the worst case]] gives a matching lower bound of order $GD\sqrt{T}$ for any algorithm.
- The source writes the feasible set as `\mathcal{K}` and the regret with `f_t` and `x_t`; this note writes $\mathcal{C}$, $\ell_t$ and $\theta_t$, as the wiki's [[Online convex optimization]] does.
