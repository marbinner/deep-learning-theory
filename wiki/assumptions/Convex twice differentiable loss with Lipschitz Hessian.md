---
type: assumption
summary: Every example's loss is convex and twice differentiable in the parameters, its Hessian is Lipschitz, and the objective adds a ridge penalty of positive strength.
axis: objective
source: "[[koh2019accuracy]]"
locator: "Appendix E.2, Assumption 1"
review: draft
---

For every example $(x, y)$ the loss $\ell(f(x;\theta), y)$ is convex and twice differentiable in the parameters $\theta$, and its Hessian is Lipschitz in $\theta$: there is a constant such that the operator norm of the difference of the Hessians at two parameter vectors is at most that constant times the distance between them. The training objective adds a ridge penalty of strength $\lambda > 0$.

```quote
The loss $\ell(x,y,\theta)$ is convex and twice-differentiable in $\theta$, with positive regularization $\lambda>0$.
Further, there exists $C_{H}\in\mathbb{R}$ such that

$$\left\|\nabla_{\theta}^{2}\ell(x,y,\theta_{1})-\nabla_{\theta}^{2}\ell(x,y,\theta_{2})\right\|_{\mathrm{op}}\leq C_{H}\left\|\theta_{1}-\theta_{2}\right\|_{2}$$

for all $(x,y)\in\mathcal{X}\times\mathcal{Y}$ and $\theta_{1},\theta_{2}\in\Theta$. This is a bound on the third derivative of $\ell$, if it exists.
```

## Remarks

The source states this as Assumption 1, together with Assumption 2 on the derivatives of the scalar evaluation function used in its propositions. The positivity of $\lambda$ makes the regularized objective strongly convex when the loss is convex.
