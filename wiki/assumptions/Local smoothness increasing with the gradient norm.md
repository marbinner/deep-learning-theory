---
type: assumption
summary: The gradient of the objective changes by at most a constant plus a multiple of its norm, times the distance, over distances below a fixed radius.
axis: objective
source: "[[koloskova2023revisiting]]"
locator: "Assumption 1.2"
review: draft
---

The training objective $\mathcal{L}$ is **locally $(L_0,L_1)$-smooth** when there are constants $L_0 > 0$ and $L_1 \ge 0$ such that for all parameters $\theta$ and $\theta'$ with $\lVert \theta - \theta' \rVert \le 1/L_1$,

$$\lVert \nabla_\theta \mathcal{L}(\theta) - \nabla_\theta \mathcal{L}(\theta') \rVert \le \bigl( L_0 + L_1 \lVert \nabla_\theta \mathcal{L}(\theta) \rVert \bigr) \lVert \theta - \theta' \rVert .$$

The bound on the distance is part of the condition: without it, the growth of the gradient would be bounded as it is under a global Lipschitz condition, which rules out functions such as $\theta \mapsto \lVert \theta \rVert^3$. At $L_1 = 0$ the condition is read as holding for every distance, which is the standard smoothness condition.

```quote
#### Assumption 1.2 ($(L_{0},L_{1})$-smoothness) .

A differentiable function $f\colon\mathbb{R}^{d}\to\mathbb{R}$ is said to be $(L_{0},L_{1})$-smooth if it verifies for all $\mathbf{x},\mathbf{y}\in\mathbb{R}^{d}$ with $\left\|\mathbf{x}-\mathbf{y}\right\|\leq\frac{1}{L_{1}}$:

$$\left\|\nabla f(\mathbf{x})-\nabla f(\mathbf{y})\right\|\leq(L_{0}+\left\|\nabla f(\mathbf{x})\right\|L_{1})\left\|\mathbf{x}-\mathbf{y}\right\|\,.$$

(4)
```

> [!notation]
> - $L_0$ — the constant part of the smoothness bound: the rate at which the gradient may change where the gradient is small.
> - $L_1$ — the coefficient of the gradient norm in the smoothness bound: how much faster the gradient may change where the gradient is large.
> - $c$ — the clipping threshold: the largest norm that a clipped update uses.
> - $\nu$ — the noise scale: the square root of the bound on the expected squared distance between the stochastic and the full gradient.

## Remarks

- The source writes the objective `f` and the parameters `x`; this note writes $\mathcal{L}$ and $\theta$, as the [[Notation]] does.
- Taking $L_1 = 0$ recovers the standard smoothness condition, [[Lipschitz gradient of the training objective]], as the source says, and the results that use this note at $L_1 = 0$ read the bound on the distance as no bound; with $L_1 > 0$ the right-hand side grows with the gradient, so an objective such as $\theta \mapsto \lVert \theta \rVert^3$ can meet it without having a gradient that is Lipschitz with one constant.
- [[Curvature growing at most linearly with the gradient norm]] is the second-order form of the same idea, used by [[zhang2020why]]; it bounds the Hessian instead of the change in the gradient, and the two conditions are stated for different results on the page [[Gradient clipping]].
- The paper uses the condition with the objective bounded below. In the deterministic bound (Theorem 2.1) the constants $L_0$ and $L_1$ enter only through the largest admissible step size, which depends on the [[Gradient clipping (definition)|clipping threshold]] $c$ and on both; in the stochastic bound (Theorem 3.3) they also appear in the noise term $\sqrt{\eta(L_0+cL_1)}$ times the [[Bounded variance of the stochastic gradient|noise scale]] $\nu$. The term that decreases with the number of steps contains neither.
