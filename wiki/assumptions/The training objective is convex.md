---
type: assumption
summary: The training objective is a convex function of the parameters on a convex domain, so that every stationary point is a global minimizer.
axis: objective
source: "[[li2023convex]]"
locator: "Definition 4"
review: draft
---

The training objective $\mathcal{L}$ is **convex** on a convex domain: for all parameters $\theta$ and $\theta'$ in it,

$$\mathcal{L}(\theta') \ge \mathcal{L}(\theta) + \nabla_\theta \mathcal{L}(\theta)^\top (\theta' - \theta) ,$$

so the objective lies above its tangent at every point and a point of zero gradient is a global minimizer. This is the case $\mu = 0$ of strong convexity, which is [[Strong convexity of the training objective]]; the source states the two together and says that a function is convex when it is strongly convex with $\mu = 0$.

```quote
A real-valued differentiable function $f:\mathcal{X}\to\mathbb{R}$ is $\mu$-strongly-convex for $\mu\geq 0$ if $\mathcal{X}$ is a convex set and $f(y)-f(x)\geq\bigl\langle\nabla f(x),y-x\bigr\rangle+\frac{\mu}{2}\left\|y-x\right\|^{2}$ for any $x,y\in\mathcal{X}$. A function is convex if it is $\mu$-strongly-convex with $\mu=0$.
```

## Remarks

- The source writes the objective `f` and the parameters `x`; this note writes $\mathcal{L}$ and $\theta$, as the [[Notation]] does.
- The domain is a convex set and need not be the whole space, which the source assumes because some of the functions its generalized smoothness condition contains blow up at a finite point (its Section 3.1.3).
- The condition is on the objective as a function of the parameters. [[Convex loss in the parameters]] states the per-example form, which implies this one because an average of convex functions is convex; the two are not the same condition and neither note claims the other.
- The convex results of [[li2023convex]] hold for the objective alone: nothing in them concerns how the objective arises from data or a network.