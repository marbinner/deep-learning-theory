---
type: assumption
summary: The loss is a valley part with a linear valley of minimizers and positive curvature across it, plus a small perturbation that drives motion along the valley.
axis: objective
source: "[[berthier2026multiple]]"
locator: "Section 2"
review: draft
---

A loss $f$ has a **sharp valley with a vanishing perturbation** when it decomposes as

$$f(\theta)=g(\theta)+\varepsilon h(\theta)$$

with $\varepsilon\ll 1$, where $g$ has a valley of minimizers that is a linear subspace. More precisely, let $\mathcal{Z}=\mathcal{U}\oplus\mathcal{W}$ be an orthogonal decomposition of the parameter space and write $\theta=(\xi,\zeta)$ with $\xi\in\mathcal{U}$ and $\zeta\in\mathcal{W}$. The valley of minimizers of $g$ is

$$\mathcal{M}=\{(0,\zeta):\zeta\in\mathcal{W}\}.$$

Let $Q(\xi,\zeta)=\nabla_\xi^2 g(\xi,\zeta)$ be the Hessian of $g$ in the directions across the valley. The condition assumes that $Q(0,\zeta)\succ 0$ for every $\zeta\in\mathcal{W}$: there is positive curvature of $g$ in the sharp directions along the valley. The stable valley is

$$\mathcal{M}_{\mathrm{S}}=\{(0,\zeta):\zeta\in\mathcal{W},\ \eta Q(0,\zeta)\preceq 2I\},$$

where $\eta>0$ is the learning rate.

> [!notation]
> - $\mathcal{Z}$ — the finite-dimensional real vector space of parameters.
> - $\xi$, $\zeta$ — the components of a parameter $\theta$ in $\mathcal{U}$ and $\mathcal{W}$, with $\theta=(\xi,\zeta)$.
> - $\mathcal{U}$ — the subspace of $\mathcal{Z}$ perpendicular to the valley.
> - $\mathcal{W}$ — the subspace of $\mathcal{Z}$ along the valley.
> - $\mathcal{M}$ — the valley of minimizers of $g$.
> - $g$ — the valley part of the loss.
> - $h$ — the perturbation that drives motion along the valley.
> - $\varepsilon$ — the small parameter multiplying the perturbation.
> - $Q$ — the Hessian of the valley part $g$ in the directions perpendicular to the valley, $Q(\xi,\zeta)=\nabla_\xi^2 g(\xi,\zeta)$.
> - $\mathcal{M}_{\mathrm{S}}$ — the stable valley: the points of $\mathcal{M}$ whose sharpness is at most $2/\eta$.

```quote
We assume that the loss function $f$ can be decomposed as $f(z)=g(z)+\varepsilon h(z)$, where $g$ defines a valley and $\varepsilon\ll 1$ is a small parameter. We denote $V=\{z\in Z:g(z)=\min g\}$ the valley of minimizers of $g$. [...] More precisely, we assume there exists an orthogonal decomposition $Z=X\oplus^{\perp}Y$, in which we decompose $z=(x,y)$, such that the valley defined by $g$ is
$$V=\{(0,y),y\in Y\}\,.$$
[...] Further, for all $z$, we denote $S(z)=\nabla^{2}_{x}g(z)$ the Hessian of $g$ in the sharp directions—those orthogonal to the valley. We assume that for all $(0,y)\in V$, $S(0,y)\succ 0$: there is some curvature of $g$ in the sharp directions along the valley.
```

## Remarks

- The source writes the parameter space as `Z`, its components as `x` and `y`, the valley as `V`, the sub-Hessian as `S(z)`, and the stable valley as `V_{\mathrm{S}}`; the wiki writes $\mathcal{Z}$, $\xi$ and $\zeta$, $\mathcal{M}$, $Q$ and $\mathcal{M}_{\mathrm{S}}$ to avoid the wiki's symbols for the input matrix, the training sample and the sharpness.
- The source says the valley can be a manifold with local coordinates; the condition stated here is the linear valley the source analyzes in Sections 2 to 6.
