---
type: assumption
aliases: [Convex loss]
summary: The loss of every example is a convex function of the parameters.
axis: objective
source: "[[hardt2016train]]"
locator: "Definition 3.4"
review: draft
---

For every example $(x,y)$ the loss is a convex function of the parameters: for all $\theta$ and $\theta'$,

$$\ell\bigl(f(x;\theta'), y\bigr) \ge \ell\bigl(f(x;\theta), y\bigr) + \nabla_\theta \ell\bigl(f(x;\theta), y\bigr)^\top (\theta' - \theta) ,$$

so that a local minimum in the parameters is a global one. The average of convex losses is convex, so the training objective is convex too.

```quote
A function $f\colon\Omega\to\mathbb{R}$ is convex if for all
$u,v\in\Omega$ we have

$$f(u)\geq f(v)+\langle\nabla f(v),u-v\rangle\,.$$
```

## Remarks

- The source writes the loss `f(w;z)` with parameters `w`; the wiki writes $\ell(f(x;\theta), y)$ and $\theta$.
- The condition is on the loss as a function of the parameters, not as a function of the prediction; a squared loss on a linear model is convex in the parameters, and a squared loss on a deep network is not.
- It is one of the conditions of the stability bound for stochastic gradient descent, [[Stochastic gradient descent is uniformly stable for convex losses]]; the non-convex case is [[Stochastic gradient descent is uniformly stable for smooth non-convex losses when its steps decay]].