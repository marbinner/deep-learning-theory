---
type: assumption
summary: The training objective is a convex function of the parameters.
axis: objective
source: "[[vaswani2019fast]]"
locator: "Section 2, Convexity"
review: draft
---

The training objective $\mathcal{L}$ is convex as a function of the parameters: for all $\theta$ and $\theta'$,

$$\mathcal{L}(\theta') \ge \mathcal{L}(\theta) + \nabla_\theta \mathcal{L}(\theta)^\top (\theta' - \theta).$$

```quote
For all points $w$, $v$ and for constants $f^{*}$, $\mu$, and $L$;

$\displaystyle f(w)$
$\displaystyle\geq f^{*}$

(Bounded below)

$\displaystyle f(v)$
$\displaystyle\geq f(w)+\langle\nabla f(w),v-w\rangle$

(Convexity)
```

## Remarks

- The source writes the objective `f`, the parameters `w` and the gradient `\nabla f`; the wiki writes $\mathcal{L}$, $\theta$ and $\nabla_\theta \mathcal{L}$.
- Convexity does not require a minimizer to exist or to be unique; the results that add a minimizer say so, and [[Strong convexity of the training objective]] is the stronger condition that gives a unique one.
