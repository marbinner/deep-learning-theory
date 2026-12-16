---
type: assumption
summary: Every random loss is smooth in the parameters, and its gradient norm is uniformly bounded over the random parameter and over each compact set of parameters.
axis: objective
source: "[[li2022uniform]]"
locator: "Assumption 1(i)"
review: draft
---

For a random draw $\xi$, let $F_\xi(\theta)$ be the random loss at parameters $\theta\in\mathbb{R}^p$. For every $\xi$, the map $\theta\mapsto F_\xi(\theta)$ is smooth, and for every compact set $K\subset\mathbb{R}^p$,

$$\sup_{\theta\in K}\sup_{\xi}\lVert\nabla_\theta F_\xi(\theta)\rVert < \infty .$$

```quote
For any $\xi$, $f(\cdot,\xi)$ is smooth. For any compact set $K\subset\mathbb{R}^{d}$, $\sup_{x\in K}\sup_{\xi}|\nabla f(x,\xi)|<\infty$.
```

> [!notation]
> - $\xi$ — the random argument of the random loss.
> - $F_\xi(\theta)$ — the random loss at parameters $\theta$ for a draw $\xi$.

## Remarks

- The source writes the random loss as `f(\cdot,\xi)`, the parameters as `x` and the parameter dimension as `d`; the wiki writes $F_\xi$, $\theta$ and $p$.
- The condition bounds the gradient of each random loss on compact sets but imposes no growth bound as the parameters go to infinity. It is paired with [[Confining random losses]] in the uniform-in-time theorem of [[li2022uniform]].
