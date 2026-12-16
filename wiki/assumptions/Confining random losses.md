---
type: assumption
summary: The random loss grows inward quadratically in the parameter norm outside a ball, with constants independent of the random draw.
axis: objective
source: "[[li2022uniform]]"
locator: "Assumption 1(i)"
review: draft
---

There exist constants $\nu>0$ and $\rho>0$, neither depending on the random draw $\xi$, such that for every $\xi$ and every $\theta\in\mathbb{R}^p$ with $\lVert\theta\rVert\ge\rho$,

$$\theta\cdot\nabla_\theta F_\xi(\theta)\ge\nu\lVert\theta\rVert^2 .$$

```quote
Moreover, $f(\cdot,\xi)$ is confining in the sense that there exist $\nu>0$, $L>0$ independent of $\xi$ such that

$$x\cdot\nabla f(x,\xi)\geq\nu|x|^{2},\quad\forall|x|\geq L.$$
```

> [!notation]
> - $\nu$ — the positive coefficient of the quadratic inward drift outside the ball.
> - $\rho$ — the radius beyond which the quadratic confinement bound holds.
> - $F_\xi(\theta)$ — the random loss at parameters $\theta$ for a draw $\xi$.
> - $\xi$ — the random argument of the random loss.

## Remarks

- The source writes the loss as `f`, the parameters as `x` and the confinement radius as `L`; the wiki writes $F_\xi$, $\theta$ and $\rho$, because $L$ is the depth of a network.
- The constants are independent of the random draw, so the local gradient bound of [[Smooth random losses with locally uniformly bounded gradients]] and this inward quadratic growth together keep the stochastic gradient descent iterates in a compact ball when the step is small.
