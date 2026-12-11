---
type: assumption
aliases: [Bounded heterogeneity at the optimum]
summary: The local gradients of the machines differ at the global minimizer by at most a constant on average over the machines.
axis: data
source: "[[woodworth2020minibatch]]"
locator: "Section 2, Eq. (4)"
review: draft
---

Let machine $m$ have its own data distribution, and let $\mathcal{L}_m$ be its local objective, so that the objective of the run is the average $\mathcal{L} = \frac{1}{M} \sum_{m=1}^{M} \mathcal{L}_m$. There is a constant $\zeta_\star \ge 0$ such that the mean squared norm of the local gradients at a minimizer $\theta^\star$ of $\mathcal{L}$ is at most its square:

$$\frac{1}{M} \sum_{m=1}^{M} \bigl\lVert \nabla_\theta \mathcal{L}_m(\theta^\star) \bigr\rVert^2 \le \zeta_\star^2 .$$

When $\zeta_\star = 0$ all local objectives share at least one minimizer; a large $\zeta_\star$ means that the local objectives disagree strongly. The condition is one-sided: it bounds the disagreement, and it does not say that the local objectives are otherwise alike, since their gradients away from $\theta^\star$ may differ even when $\zeta_\star = 0$.

```quote
Central to our analysis will be a parameter $\zeta_{*}^{2}$ which, in some sense, describes the level of heterogeneity in the problem. [...] Following prior work [12, 10], we define

$$\zeta_{*}^{2}=\frac{1}{M}\sum_{m=1}^{M}\left\|\nabla F_{m}(x^{*})\right\|^{2}$$

(4)

Since $\frac{1}{M}\sum_{m=1}^{M}\nabla F_{m}(x^{*})=\nabla F(x^{*})=0$, this captures, in some sense, the variation in the local gradients at the optimum. When $\zeta_{*}^{2}=0$, all $F_{m}$ share at least one minimizer, and when $\zeta_{*}^{2}$ is large, there is great disagreement between the local objectives.
```

> [!notation]
> - $M$ — the number of machines, each with its own data distribution.
> - $\zeta_\star$ — the level of heterogeneity: an upper bound on the root of the mean squared norm of the local gradients at a global minimizer.

## Remarks

- The source writes the parameters as `x`, the local objectives as `F_m` and the minimizer as `x^*`; the wiki writes $\theta$, $\mathcal{L}_m$ and $\theta^\star$.
- The measure is taken at the optimum only. The source's companion condition bounds the disagreement at every point instead, which is stronger, and its upper bound for local SGD is stated in terms of that one; it says that a bound in terms of this weaker measure would be preferable but is not what its upper bound uses.
- The condition is on the data and the targets together, and the source attributes the disagreement to the machines' different data distributions; it is recorded here on the data part of the setup.
