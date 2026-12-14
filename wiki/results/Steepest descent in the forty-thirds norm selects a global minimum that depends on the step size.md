---
type: result
summary: In a two-point least squares problem, steepest descent in the forty-thirds norm converges to a global minimum that depends on the step size, and not to the minimum-norm interpolator even as the step size goes to zero.
rigor: empirical
provenance: published
source: "[[gunasekar2018characterizing]]"
locator: "Example 5"
assumes: ["[[Linear predictor]]", "[[More parameters than samples]]", "[[Squared loss]]", "[[Steepest descent in a norm]]", "[[No explicit regularization]]", "[[Zero initialization]]"]
shows: ["[[Implicit bias]]"]
unreported: [data, target]
review: draft
---

Consider the [[linear predictor]] trained on the two examples $(x_1 = (1, 1, 1), y_1 = 1)$ and $(x_2 = (1, 2, 0), y_2 = 10)$ with the [[squared loss]], by [[steepest descent in a norm]] with respect to the $\ell_{4/3}$ norm. This is the underdetermined case of the section, $n < d$: two examples in three dimensions. The source reports the trajectories at several step sizes (Figure 1(c)), from the zero initialization $w_0 = (0, 0, 0)$ that the figure's caption gives: the iterates converge to a global minimum that depends on the step size. The paper reports the failure "even for $\ell_p$ norms where $\lVert \cdot \rVert_p^2$ is smooth and strongly convex" (line 305); it does not state that $\lVert \cdot \rVert_{4/3}^2$ has this property. And in the continuous limit $\eta \to 0$, the iterates do not converge to the interpolator of smallest $\ell_{4/3}$ norm,

$$w_\infty \neq \arg\min_{w \in \mathcal{G}} \lVert w \rVert_{4/3} ,$$

where $\mathcal{G}$ is the set of global minima of the training loss. The expected characterization of gradient descent, that the limit is the interpolator closest to the initialization in the norm of the update, fails for this norm.

```quote
Consider minimizing $\mathcal{L}(w)$ with dataset $\{(x_{1}=[1,1,1],y_{1}=1),(x_{2}=[1,2,0],y_{2}=10)\}$ and loss $\ell(u,y)=(u-y)^{2}$ using steepest descent updates w.r.t. the $\ell_{4/3}$ norm. The empirical results for this problem in Figure 1(c) clearly show that even for $\ell_{p}$ norms where the $\|.\|^{2}_{p}$ is smooth and strongly convex, the corresponding steepest descent converges to a global minimum that depends on the step-size. Further, even in the continuous step-size limit of $\eta\to 0$, ${w_{(t)}}$ does not converge to $\argmin_{w\in\mathcal{G}}\|w-{{w_{(0)}}}\|$.
```

> [!notation]
> - $\mathcal{G}$ — the set of global minima of the training loss.

## Method

In the source, Example 5, with the trajectories in Figure 1(c): steepest descent with respect to the $\ell_{4/3}$ norm on the two-point squared-loss problem above, from the zero initialization, at several step sizes; the limit global minimum moves with the step size, and the limit at $\eta \to 0$ is not the minimum-$\ell_{4/3}$-norm interpolator. The source reports this as an empirical observation, not as a proved statement.

## Remarks

- This is the answer of [[Step size and solution selection]] for steepest descent: two stable step sizes lead to different limiting predictors, and the failure persists as the step size goes to zero, so it is not a large-step-size effect.
- The norm $\lVert \cdot \rVert_{4/3}$ is neither the Euclidean norm of gradient descent nor a quadratic norm, for which the closest-interpolator characterization does hold; the paper reports the failure "even for $\ell_p$ norms where the $\lVert \cdot \rVert_p^2$ is smooth and strongly convex", and does not state that $\lVert \cdot \rVert_{4/3}^2$ has this property.
- The example says nothing about the exponential loss, for which [[Steepest descent in a norm converges to the maximum-margin separator of its ball]] gives a direction characterization for every norm; here the loss is the squared loss, which does not drive the iterates to infinity, and the question is which of the many global minima the iterates reach.
- The source states this as an empirical observation on one dataset; it does not prove that the limit depends on the step size for every dataset, nor for which other norms.