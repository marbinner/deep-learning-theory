---
type: result
summary: Under the infinity norm the steepest descent update is a multiple of the sign of the gradient, which is the direction of sign descent.
rigor: proved
kind: proposition
provenance: published
source: "[[bernstein2024old]]"
locator: "Proposition 2"
assumes: ["[[Steepest descent in a norm]]"]
uses: ["[[Sign descent (definition)]]", "[[Steepest descent separates its step size from its direction]]"]
about: ["[[Steepest descent under a norm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $g$ be the gradient of the training objective at the current parameters, let $\kappa > 0$ be the sharpness, and take the norm of [[steepest descent in a norm]] to be the $\ell_\infty$ norm, $\lVert w \rVert_\infty = \max_j \lvert w_j \rvert$. Its dual norm is the $\ell_1$ norm, and the update is

$$\Delta w = -\frac{\lVert g \rVert_1}{\kappa} \operatorname{sign}(g) ,$$

coordinate by coordinate. Every coordinate moves by the same amount, in the direction opposite to its gradient, and the step length is the $\ell_1$ norm of the gradient divided by the sharpness. The direction is that of [[Sign descent (definition)|sign descent]]: it is the sign vector of the gradient, which does not depend on the size of the gradient, and rescaling the gradient by a positive constant rescales the whole update and leaves only its direction unchanged.

```quote
Proposition 2 (Sign descent as steepest descent under the infinity norm) . For any gradient vector ${\bm{g}}\in\mathbb{R}^{n}$ and sharpness $\lambda>0$, it holds that: $\displaystyle\argmin_{\Delta{\bm{w}}\in\mathbb{R}^{n}}\left[{\bm{g}}^{\top}\Delta{\bm{w}}+\frac{\lambda}{2}\,\|{\Delta{\bm{w}}}\|_{\infty}^{2}\right]=-\frac{\|{{\bm{g}}}\|_{1}}{\lambda}\,\operatorname{sign}({\bm{g}}).$
```

## Proof

In the source, Proposition 2, which applies Proposition 1 to the $\ell_\infty$ norm: one unit vector of largest inner product with $g$ is $\operatorname{sign}(g)$, and the dual norm of the $\ell_\infty$ norm is the $\ell_1$ norm, so the step size is $\lVert g \rVert_1 / \kappa$.

## Remarks

- The source writes the sharpness as `\lambda`; this note writes $\kappa$, as [[Steepest descent separates its step size from its direction]] does.
- The direction of the update is a sign vector, but the step length is not: it is the $\ell_1$ norm of the gradient, so a dense gradient of many small entries gives a longer step than a sparse gradient of the same $\ell_\infty$ size.
- The source proves the same update in a second form, as steepest descent under the largest $\ell_1 \to \ell_\infty$ operator norm over the layers of a network (Proposition 3). That norm of a flattened weight vector is its $\ell_\infty$ norm, so the two problems have the same solution.
- [[Sign descent (definition)]] is written with a stochastic gradient and a learning rate. The statement here is about the direction that one step takes, which the learning rate multiplies.
