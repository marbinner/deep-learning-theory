---
type: assumption
summary: The loss of every training example is non-negative at every parameter value.
axis: objective
source: "[[ma2018power]]"
locator: "Section 3"
review: draft
---

For every training example $i$, the loss is non-negative at every parameter value:

$$\ell_i(\theta) \ge 0 \qquad \text{for all } \theta \text{ and all } i = 1, \dots, n.$$

```quote
We consider a standard setting of ERM where for all $1\leq i\leq n$, $\ell_{i}$ is non-negative, $\beta$-smooth and convex. Moreover, $\mathcal{L}({\boldsymbol{w}})=\frac{1}{n}\sum_{i=1}^{n}\ell_{i}({\boldsymbol{w}})$ is
$\lambda$-smooth and
$\alpha$-strongly convex.
It is easy to see that $\beta\geq\lambda$. This setting is naturally satisfied in many problems, e.g., in least-squares linear regression with full rank sample covariance matrix.
```

## Remarks

- The source writes the per-example losses `\ell_i` and the parameter vector `w`; the wiki writes $\ell_i$ and $\theta$. The quote also states the smoothness and convexity conditions, which are separate assumptions.
- Together with [[Interpolation of the per-example losses]], non-negativity makes the common minimizer $\theta^\star$ a global minimizer of every per-example loss, with value zero.
