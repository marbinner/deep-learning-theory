---
type: assumption
summary: The weight vector starts at a random point on the sphere of a fixed radius.
axis: initialization
source: "[[liu2020early]]"
locator: "Appendix A.1"
review: draft
---

The weight vector $w_0$ of the [[Linear predictor|linear predictor]] starts at a point drawn at random on the sphere of radius $s$ in $\mathbb{R}^p$. The radius is a fixed positive constant.

> [!notation]
> - $s$ — the radius of the sphere on which the initial weight vector lies.

```quote
We assume that $\theta_{0}$ is initialized randomly on the sphere with radius $2$, and then optimized to minimize $\mathcal{L}$ via gradient descent with fixed step size $\eta<1$. We denote the iterates by $\theta_{t}$.
```

## Remarks

- The source fixes the radius at $2$; this note leaves it as $s$, and a result that uses it states the value.
- The source writes the initial weight vector as `\theta_0` and its dimension as `p`; this note writes $w_0$ for the weight vector of the [[Linear predictor|linear predictor]].
- The draw is on the sphere and not from a Gaussian: the norm of the initial weight vector is fixed.
