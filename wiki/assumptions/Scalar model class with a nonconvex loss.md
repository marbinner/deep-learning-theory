---
type: assumption
summary: The model class is the unit interval of a scalar parameter, and the loss on each of the two data points is the nonconvex curve drawn in Figure 4.
axis: [architecture, objective]
source: "[[sagawa2020distributionally]]"
locator: "Section 4, Counterexample 1"
review: draft
---

The model class is the interval from zero to one of a scalar parameter. On each of the two data points the loss is the nonconvex function of the parameter drawn in Figure 4.

```quote
However, this equivalence breaks down when the loss $\ell$ is non-convex:

#### Counterexample 1 .

Consider a uniform data distribution $P$ supported on two points $\mathcal{Z}=\{z_{1},z_{2}\}$,
and let $\ell(\theta;z)$ be as in Figure 4,
with $\Theta=[0,1]$.
```

## Remarks

- The source writes the parameter interval as `\Theta=[0,1]` and refers to the two loss curves in Figure 4; it does not give an algebraic formula for them in the text. This note writes the model class as an interval of a scalar parameter because `\Theta` is the neural tangent kernel throughout the wiki.
- The condition joins the function class and the loss because the loss curves are the nonconvex functions of the scalar parameter of the counterexample. It implies neither convexity nor a specific architecture, and it is not a condition on a neural network.
