---
type: result
summary: Along the gradient descent central flow the training loss is monotonically decreasing for almost every time.
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2025understanding]]"
locator: "Proposition 1 and Appendix A.2.3"
assumes: ["[[Central flow of gradient descent]]", "[[Three-times differentiable training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Central flow]]"]
review: draft
---

Let $\mathcal{L}$ be a [[Three-times differentiable training objective|three-times differentiable training objective]], let $\theta_t$ be the trajectory of the [[Central flow of gradient descent|gradient descent central flow]], and let $t$ be its time. Then for almost all $t\ge 0$,

$$\frac{\mathrm{d}\mathcal{L}(\theta_t)}{\mathrm{d}t}\le 0.$$

```quote
Under the central flow $w(t)$, we have $\frac{d}{dt}L(w(t))\leq 0$.
See Section A.2.3 for the proof. The intuition is that, even after the negative gradient is projected onto the tangent cone of the stable region, it will still be negatively aligned with the gradient.
```

## Proof

In the source, Appendix A.2.3 proves that along the projected flow the rate of change of the loss is minus the learning rate times the squared norm of the projected negative gradient, which is non-positive (Lemma 3), using the chain rule, positive homogeneity of projection onto a convex cone, and the orthogonality of a projection to its residual.

## Remarks

- The source writes the loss as `L(w)` and the flow as the projection onto the tangent cone of the stable set; the wiki writes $\mathcal{L}(\theta_t)$.
- The result is a property of the central flow as defined; it does not by itself say that gradient descent follows that flow.
