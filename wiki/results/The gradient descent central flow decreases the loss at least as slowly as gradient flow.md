---
type: result
summary: Along the gradient descent central flow the loss decreases at a rate no faster than along gradient flow with the same learning rate.
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2025understanding]]"
locator: "Proposition 2 and Appendix A.2.3"
assumes: ["[[Central flow of gradient descent]]", "[[Three-times differentiable training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Central flow]]"]
review: draft
---

Let $\mathcal{L}$ be a [[Three-times differentiable training objective|three-times differentiable training objective]], let $\theta_t$ be the trajectory of the [[Central flow of gradient descent|gradient descent central flow]] with step size $\eta>0$, and let $t$ be its time. Then for almost all $t\ge 0$,

$$-\eta\lVert\nabla_\theta\mathcal{L}(\theta_t)\rVert^2\le\frac{\mathrm{d}\mathcal{L}(\theta_t)}{\mathrm{d}t}\le 0.$$

The right inequality is [[The loss decreases monotonically along the gradient descent central flow]]; the left says that the central flow decreases the loss no faster than gradient flow with the same learning rate, whose derivative is $-\eta\lVert\nabla_\theta\mathcal{L}(\theta_t)\rVert^2$.

```quote
Under the GD central flow (Definition 5), for almost all $t$, the slope of the loss curve is less steep than that of gradient flow:
$$\displaystyle-\eta\|\nabla L(w(t))\|^{2}\leq\frac{dL(w(t))}{dt}.$$
(99)
```

## Proof

In the source, Appendix A.2.3 proves that projection onto a convex cone does not increase the norm of a vector: the squared norm of the vector equals the squared norm of its projection plus the squared norm of the residual, and is therefore at least the squared norm of its projection. Combining this with the derivative of Lemma 3, that the rate of change of the loss is minus the learning rate times the squared norm of the projected negative gradient, gives the bound.

## Remarks

- The source writes the loss as `L(w)`, the parameters as `w` and the sharpness as `S(w)`; the wiki writes $\mathcal{L}(\theta_t)$.
- The source interprets the slower decrease as the loss gradient spent on raising the sharpness being projected out.
- Neither proposition says that the discrete iterates of gradient descent track the central flow; that is the empirical claim of [[The central flow tracks the time-averaged trajectory of gradient descent at the edge of stability]].
