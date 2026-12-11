---
type: definition
kind: quantity
summary: The distance from the initial parameters to a minimizer of the objective, the constant that sets the optimal step size of a subgradient method.
source: "[[defazio2023dadaptation]]"
locator: "Section 1"
review: draft
---

The **distance to the solution** is the Euclidean distance from the initial parameters $\theta_0$ to a minimizer of the objective,

$$D = \lVert \theta_0 - \theta^\star \rVert ,$$

where $\theta^\star$ is any minimizer of the objective $\mathcal{L}$, that is any point with $\mathcal{L}(\theta^\star) = \min_\theta \mathcal{L}(\theta)$. The optimal step size of the subgradient method is proportional to it, so a method that does not know $D$ does not know how large a step to take.

```quote
In particular, denote $x_{*}$ to be any minimizer of $f$, $D$ to be the associated distance $D=\left\|x_{0}-x_{*}\right\|$, and $f_{*}$ to be the optimal value, $f_{*}=f(x_{*})$.
```

> [!notation]
> - $D$ — the distance from the initial parameters to a minimizer.

## Remarks

- The source writes the optimization variable `x`, so its distance is `||x_0 - x_*||`; the wiki writes the parameters $\theta$ and a minimizer $\theta^\star$.
- $D$ depends on the point the method starts from, not only on the objective, so two runs of one method from two starting points have two distances.
- The distance is what the step sizes of the subgradient method and of AdaGrad need in their numerator; see [[D-Adaptation]] and [[Prodigy]], which estimate it.
