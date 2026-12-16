---
type: definition
aliases: [Strict saddle point]
kind: property
summary: A critical point whose Hessian has a strictly negative eigenvalue, so that the objective falls in some direction.
axis: objective
source: "[[panageas2016gradient]]"
locator: "Section 2, Definition 1"
review: draft
---

A [[Critical point|critical point]] $\theta^\star$ of the training objective $\mathcal{L}$ is a **strict saddle** when its Hessian has a strictly negative eigenvalue,

$$\lambda_{\min}\bigl(H(\theta^\star)\bigr) < 0 ,$$

where $H$ is the Hessian of the objective. Along an eigenvector $v$ of $H(\theta^\star)$ with a negative eigenvalue the objective falls in both directions along that line, so $\theta^\star$ is not a local minimum; if it also has a positive eigenvalue, it is neither a local minimum nor a local maximum. A margin can be required instead of a single negative eigenvalue, $\lambda_{\min}(H(\theta^\star)) \le -\alpha$ for some $\alpha > 0$, and then the saddle is called $\alpha$-strict, as [[du2017gradient]] writes it.

```quote
A critical point $\mathbf{x}^{*}$ of $f$ is a saddle point if for all neighborhoods $U$ around $\mathbf{x}^{*}$ there are $\mathbf{y},\mathbf{z}\in U$ such that $f(\mathbf{z})\leq f(\mathbf{x}^{*})\leq f(\mathbf{y})$. [...] A critical point $\mathbf{x}^{*}$ of $f$ is a strict saddle if $\lambda_{\min}(\nabla^{2}f(\mathbf{x}^{*}))<0$ (minimum eigenvalue of matrix $\nabla^{2}f(\mathbf{x}^{*})$ is negative).
```

> [!notation]
> - $v$ — an eigenvector of the Hessian at the critical point.
> - $\alpha$ — the margin by which the smallest eigenvalue of the Hessian is required to be negative, in the definition of an $\alpha$-strict saddle.

## Remarks

- The source writes the objective `f`, the parameter vector `x`, and gives the neighbourhood a letter `U` of its own, which in this wiki stands for the upper bound on the curvature ([[Lipschitz gradient of the training objective]]); the two are unrelated. The source's *saddle point* is defined by points above and below the critical point in every neighbourhood, and its *strict* saddle separately by a strictly negative Hessian eigenvalue; every strict saddle is a saddle point in this sense, since a negative eigenvector gives points with value below $\mathcal{L}(\theta^\star)$ while $\theta^\star$ itself gives the value above, but a saddle point need not be strict.
- The index of a strict saddle is at least one, and the [[Index of a critical point|index]] counts how many directions there are.
- [[dauphin2014identifying]] restrict its analysis to the non-degenerate strict saddles, the critical points at which the Hessian is not singular, and excludes the degenerate ones from what it says about the optimizers.
- A strict saddle need not be isolated: the example of [[panageas2016gradient]], Section 4.1, has a whole line of strict saddles, and [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] is what shows that the strictness of a saddle is what gradient descent needs to escape it, and not its isolation.