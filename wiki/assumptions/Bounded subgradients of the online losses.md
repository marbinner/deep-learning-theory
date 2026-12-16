---
type: assumption
summary: The gradients or subgradients of every loss in the online sequence are bounded in norm by the same constant, so each loss is Lipschitz on the feasible set.
axis: objective
source: "[[hazan2019introduction]]"
locator: "Section 2.1"
uses: ["[[Online convex optimization]]"]
review: draft
---

Every gradient or subgradient $g_t \in \partial \ell_t(\theta)$ of every loss $\ell_t$ in the online sequence satisfies $\lVert g_t \rVert \le G$ at every $\theta \in \mathcal{C}$, where $G > 0$ is a constant independent of $t$ and $\theta$. This implies that every loss $\ell_t$ is $G$-Lipschitz on the feasible set $\mathcal{C}$: for all $\theta, \theta' \in \mathcal{C}$,

$$\lvert \ell_t(\theta) - \ell_t(\theta') \rvert \le G \lVert \theta - \theta' \rVert .$$

```quote
We denote by $G>0$ an upper bound on the norm of the subgradients of $f$ over $\mathcal{K}$, i.e., $\|\nabla f(\mathbf{x})\|\leq G$ for all $\mathbf{x}\in\mathcal{K}$. Such an upper bound implies that the function $f$ is Lipschitz continuous with parameter $G$, that is, for all $\mathbf{x},\mathbf{y}\in\mathcal{K}$

$$|f(\mathbf{x})-f(\mathbf{y})|\leq G\|\mathbf{x}-\mathbf{y}\|.$$
```

> [!notation]
> - $G$ — the bound on the norm of the gradient or subgradient of every online loss.
> - $g_t$ — a gradient or subgradient of the loss $\ell_t$ at the current point.
> - $\mathcal{C}$ — the feasible set of the online problem.

## Remarks

- The source writes the loss as `f`, the feasible set as `\mathcal{K}` and the point as `\mathbf{x}`; this note writes $\ell_t$, $\mathcal{C}$ and $\theta$, as in [[Online convex optimization]].
- The bound is uniform over the steps and over the feasible set. It is the online analogue of [[Lipschitz loss in the parameters]], which assumes the same kind of bound for the loss of one supervised example; here the losses are the arbitrary functions of the online sequence.
- A bounded $G$ keeps the gradient step bounded and makes the loss Lipschitz, which the regret analyses of [[Online gradient descent]] need.
