---
type: definition
kind: object
summary: A state of a continuous-time dynamical system at which the squared speed has a local minimum while the speed itself is nonzero.
source: "[[dinc2026ghost]]"
locator: "Section II.1, Definition (Slow point)"
review: draft
---

For a continuous-time dynamical system, the squared speed is half the squared norm of its vector field. A **slow point** is a state at which the gradient of the squared speed vanishes, the Hessian of the squared speed is positive definite, and the speed itself is nonzero. It is therefore a strict local minimum of the speed at which the flow does not vanish, unlike a [[Fixed point]] ([[dinc2026ghost]], Section II.1).

```quote
We define a slow point at a location $\boldsymbol{x}^{*}$ as one that satisfies the following conditions:
[...]
$$\boldsymbol{\nabla}s(\boldsymbol{x}^{*})=\boldsymbol{0},\qquad\boldsymbol{\nabla}^{2}s(\boldsymbol{x}^{*})\succ\boldsymbol{0},\qquad s(\boldsymbol{x}^{*})\neq 0.$$
[...]
The first condition ensures that the energy function has an extremum at $\boldsymbol{x}^{*}$, the second makes it a local minimum [...] the third guarantees that the flow does not vanish at $\boldsymbol{x}^{*}$, i.e., creating a distinction between fixed and slow points.
```

## Remarks

- The source uses the critical points of the squared speed to identify transient slowdowns in trained recurrent networks (Section IV.1).
- A slow point can be a member of a slow-point manifold; the source notes that its definition can be reworked to accommodate manifolds, which it does not need for its one-dimensional canonical model (Section II.1).
