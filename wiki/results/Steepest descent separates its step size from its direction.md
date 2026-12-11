---
type: result
summary: The update of steepest descent in a norm is the dual norm of the gradient divided by the sharpness, times the unit vector of the norm ball that has the largest inner product with the gradient.
rigor: proved
kind: proposition
provenance: published
source: "[[bernstein2024old]]"
locator: "Proposition 1"
assumes: ["[[Steepest descent in a norm]]"]
about: ["[[Steepest descent under a norm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $g$ be the gradient of the training objective at the current parameters, let $\kappa > 0$ be the sharpness of the local quadratic model, and let $\lVert \cdot \rVert$ be the norm on the parameter space, with dual norm $\lVert \cdot \rVert_\star$. The update of [[steepest descent in a norm]],

$$\Delta w = \arg\min_{\Delta w} \; g^\top \Delta w + \frac{\kappa}{2} \lVert \Delta w \rVert^2 ,$$

is

$$\Delta w = -\frac{\lVert g \rVert_\star}{\kappa} \, z^\star , \qquad z^\star = \arg\max_{\lVert z \rVert = 1} g^\top z .$$

The step size $\lVert g \rVert_\star / \kappa$ is the dual norm of the gradient divided by the sharpness, and the direction $z^\star$ is the unit vector of the norm ball that has the largest inner product with the gradient. The source calls this the dual description of steepest descent: the direction is the unit vector that the norm selects, the length is the dual norm of the gradient divided by the sharpness, and the norm therefore enters both.

```quote
Proposition 1 (Steepest descent) . For any ${\bm{g}}\in\mathbb{R}^{n}$ thought of as “the gradient” and any $\lambda\geq 0$ thought of as “the sharpness”, and for any norm $\|{\cdot}\|:\mathbb{R}^{n}\to\mathbb{R}$ with dual norm $\|{\cdot}\|^{\dagger}$: $\displaystyle\argmin_{\Delta{\bm{w}}\in\mathbb{R}^{n}}\left[{\bm{g}}^{\top}\Delta{\bm{w}}+\frac{\lambda}{2}\,\|{\Delta{\bm{w}}}\|^{2}\right]=-\frac{\|{{\bm{g}}}\|^{\dagger}}{\lambda}\cdot\argmax_{\|{{\bm{t}}}\|=1}{\bm{g}}^{\top}{\bm{t}}.$
```

> [!notation]
> - $g$ — the gradient of the training objective at the current parameters.
> - $\kappa$ — the sharpness of the local quadratic model, the coefficient of the squared norm of the update.
> - $z$ — a unit vector of the norm ball, a candidate step direction; $z^\star$ is the one of largest inner product with the gradient.

## Proof

In the source, Proposition 1, proved in Appendix B by writing the update as a nonnegative multiple of a unit vector: the minimizing direction is the unit vector of largest inner product with $-g$, and the minimizing magnitude is $\lVert g \rVert_\star / \kappa$.

## Remarks

- The source writes the sharpness as `\lambda`; this wiki uses $\lambda$ for the strength of a penalty, so this note writes $\kappa$.
- [[Steepest descent in a norm]] fixes the sharpness at one, in the penalty $\tfrac{1}{2} \lVert v \rVert^2$; setting $\kappa = 1$ above gives the update of that note.
- The direction $z^\star$ need not be unique, and then so is the update; [[gunasekar2018characterizing]] (Section 2.4) says that any minimizer of the steepest descent problem is a valid update.
- The step size is the dual norm of the gradient, not its norm: the gradient is measured in the norm dual to the one that measures the update, so the two sizes are read in different geometries.
