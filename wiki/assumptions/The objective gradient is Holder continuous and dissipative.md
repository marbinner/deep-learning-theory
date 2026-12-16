---
type: assumption
summary: The gradient of the objective is Hölder continuous, the gradient at the origin is bounded, and the objective is dissipative outside a compact set.
axis: objective
source: "[[nguyen2019first]]"
locator: "A 3, A 4 and A 5"
review: draft
---

There are constants $\gamma$, $M$, $G$, $\kappa_1$ and $\kappa_0$ with $\frac{1}{2}<\gamma<\min\{1/\sqrt{2},\alpha/2\}$ and $\kappa_1>0$, $\kappa_0\ge0$, such that the objective $\mathcal{L}$ satisfies, for all parameters $\theta$ and $\theta'$,

$$\lVert\nabla_\theta\mathcal{L}(\theta)-\nabla_\theta\mathcal{L}(\theta')\rVert\le M\lVert\theta-\theta'\rVert^\gamma,\qquad \lVert\nabla_\theta\mathcal{L}(0)\rVert\le G,$$

and

$$\theta^\top\nabla_\theta\mathcal{L}(\theta)\ge \kappa_1\lVert\theta\rVert^{1+\gamma}-\kappa_0 .$$

Here $\alpha$ is the tail index of the stable component of the noise, as in [[The gradient noise is isotropic Gaussian plus stable Levy noise]].

```quote
The gradient of $f$ is $\gamma$-Hölder continuous with $\frac{1}{2}<\gamma<\min\{\frac{1}{\sqrt{2}},\frac{\alpha}{2}\}$:

$\displaystyle\|\nabla f(x)-\nabla f(y)\|\leq M\|x-y\|^{\gamma},\qquad\forall x,y\in\mathbb{R}^{d}.$

#### A 4 .

The gradient of $f$ satisfies the following assumption:
$\|\nabla f(0)\|\leq B$.

#### A 5 .

For some $m>0$ and $b\geq 0$, $f$ is $(m,b,\gamma)$-dissipative:
$\langle x,\nabla f(x)\rangle\geq m\|x\|^{1+\gamma}-b$, $\forall x\in\mathbb{R}^{d}$.
```

> [!notation]
> - $\gamma$ — the Hölder exponent of the objective gradient.
> - $M$ — the Hölder constant of the objective gradient.
> - $G$ — the bound on the norm of the objective gradient at the origin; the source writes it `B`.
> - $\kappa_1$ — the coefficient of the dissipative inward drift.
> - $\kappa_0$ — the additive constant in the dissipative bound.
> - $\alpha$ — the tail index of the stable noise.

## Remarks

- The source writes the objective as `f`, the parameters as `x` and the bound at the origin as `B`; the wiki writes $\mathcal{L}$, $\theta$ and $G$, because $B$ is the batch size.
- Assumption A4 of the source is included here as the bound on the gradient at the origin; all three conditions restrict the objective alone.
