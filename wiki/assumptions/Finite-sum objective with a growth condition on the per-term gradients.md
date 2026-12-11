---
type: assumption
summary: The objective is a finite sum of terms with a Lipschitz gradient that is bounded below, and the per-term gradients obey a growth condition with two constants.
axis: objective
source: "[[zhang2022adamconverge]]"
locator: "Assumptions 2.1 and 2.2"
review: draft
---

The objective is a finite sum $f = \frac{1}{n}\sum_{i=0}^{n-1} f_i$ of terms that each have an $L$-Lipschitz gradient, and the whole objective is bounded below by a finite constant $f_{\min}$. The per-term gradients and the gradient of the whole sum obey the growth condition

$$\sum_{i=0}^{n-1} \lVert \nabla f_i(x) \rVert^2 \le D_1 \lVert \nabla f(x) \rVert^2 + D_0 \qquad \text{for all } x,$$

with constants $D_0, D_1 \ge 0$. At $D_1 = 1/n$ the condition is the constant-variance condition with constant $D_0/n$; at $D_0 = 0$ it is the strong growth condition, under which every per-term gradient vanishes at a point where the whole gradient does.

```quote
In our analysis, we make the assumptions below. [...] we consider $x\in\mathbb{R}^{d}$ and $f_{i}(x)$ satisfies gradient Lipschitz continuous with constant $L$. We assume $f(x)$ is lower bounded by a finite constant $f^{*}$. [...] Assumption 2.2. $f_{i}(x)$ and $f(x)$ satisfy: $\sum_{i=0}^{n-1}\left\|\nabla f_{i}(x)\right\|_{2}^{2}\leq D_{1}\|\nabla f(x)\|_{2}^{2}+D_{0},\forall x\in\mathbb{R}^{d}.$ Assumption 2.2 is quite general.
```

The source introduces the second assumption with the words "$f_{i}(x)$ and $f(x)$ satisfy" before the displayed inequality, and states it as that inequality.

> [!notation]
> - $f_{\min}$ — the smallest value of the objective; the source writes it `$f^{*}$`.
> - $D_0$, $D_1$ — the constants of the growth condition: $D_1$ scales the gradient norm of the whole sum and $D_0$ is the part that stays when the whole gradient vanishes.

## Remarks

- The condition relates the noise of the individual terms to the gradient of the whole objective; it does not bound the gradients themselves, which is why the convergence result built on it does not assume bounded gradients.
- When $D_0 > 0$ the source calls the problem non-realizable and the adaptive methods converge only to a neighbourhood of the critical points; when $D_0 = 0$ they converge to critical points.
- The source uses it in [[Vanilla Adam converges when the second-moment decay rate is large and the first-moment decay rate stays below its square root]].