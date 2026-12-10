---
type: assumption
axis: objective
summary: The training objective is twice continuously differentiable and grows at least as a power of the distance from its minimizer outside a ball.
source: "[[durmus2016nonasymptotic]]"
locator: "Section 3.1, H 1"
implies: ["[[Loss that grows without bound at infinity]]"]
review: draft
---

The training objective $\mathcal{L}$ is twice continuously differentiable, and there are constants $\rho>0$, $\alpha \in (1,2]$ and $M_\rho \ge 0$ such that, for every $\theta$ with $\lVert \theta - \theta^\star \rVert \ge M_\rho$,

$$\langle \nabla_\theta \mathcal{L}(\theta), \theta - \theta^\star \rangle \ge \rho \, \lVert \theta - \theta^\star \rVert^\alpha,$$

where $\theta^\star$ is the global minimizer whose existence the source derives from this condition. The source takes $\mathcal{L}(\theta^\star)=0$ without loss of generality. The condition makes the objective grow at least as fast as a power of the distance from the minimizer, so that it is unbounded off compact sets and the Gibbs distribution is normalizable.

> [!notation]
> - $\rho$ — the rate of the growth of the objective away from its minimizer.
> - $\alpha$ — the exponent of that growth, between one and two.
> - $M_\rho$ — the radius beyond which the growth condition holds.

```quote
Assume first that the potential is superexponential outside a ball. This is a rather weak assumption (we do not assume convexity here). H 1 . The potential $U$ is twice continuously differentiable and there exist $\rho>0$, $\alpha\in\left(1,2\right]$ and $M_{\rho}\geq 0$ such that for all $x\in\mathbb{R}^{d}$, $\left\|x-x^{\star}\right\|\geq M_{\rho}$, $\left\langle\nabla U(x),x-x^{\star}\right\rangle\geq\rho\left\|x-x^{\star}\right\|^{\alpha}$. [...] Under H 1, the potential $U$ is unbounded off compact set. Since $U$ is continuous, it has a global minimizer $x^{\star}$, which is a point at which $\nabla U(x^{\star})=0$. Without loss of generality, it is assumed that $U(x^{\star})=0$.
```

## Remarks

- The source writes the potential as `U`, the state as `x` and the dimension as `d`; they are $\mathcal{L}$, $\theta$ and $p$ here. The source's inverse temperature is one, folded into the potential.
- Under the condition the objective is unbounded off compact sets (Section 3.1), so it implies [[Loss that grows without bound at infinity]].
- The condition is weaker than convexity: the source says explicitly that it does not assume convexity.
