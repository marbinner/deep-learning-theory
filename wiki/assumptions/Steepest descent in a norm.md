---
type: assumption
summary: Training runs steepest descent with respect to a fixed norm, the update of smallest norm that decreases the loss the most; gradient descent is the case of the Euclidean norm.
axis: algorithm
source: "[[gunasekar2018characterizing]]"
locator: "Section 2.4"
review: draft
---

Training runs **steepest descent** with respect to a fixed norm $\lVert \cdot \rVert$: at each step the update is the direction of smallest norm that makes the first-order decrease of the loss as large as possible,

$$w_{t+1} = w_t + \eta_t \, \Delta w_t, \qquad \Delta w_t = \arg\min_{v} \; \langle \nabla \mathcal{L}(w_t), v \rangle + \tfrac{1}{2} \lVert v \rVert^2 ,$$

equivalently $-\nabla \mathcal{L}(w_t) \in \partial \lVert \Delta w_t \rVert^2$, so that $\langle \Delta w_t, -\nabla \mathcal{L}(w_t) \rangle = \lVert \Delta w_t \rVert^2 = \lVert \nabla \mathcal{L}(w_t) \rVert_\star^2$, where $\lVert \cdot \rVert_\star$ is the dual norm. The Euclidean norm gives [[Gradient descent (definition)|gradient descent]] and the $\ell_1$ norm gives coordinate descent. The size of a gradient is measured in the dual norm: it is the largest inner product with a vector of norm at most one.

```quote
Gradient descent is also a special case of steepest descent (SD) w.r.t a generic norm $\|.\|$ (Boyd and Vandenberghe, 2004) with updates given by, [...] The optimality of $\Delta{w_{(t)}}$ in eq. (11) requires $-\nabla{\mathcal{L}}({w_{(t)}})\in\partial\|\Delta{w_{(t)}}\|^{2}$, which is equivalent to, [...]
```

> [!notation]
> - $\Delta w_t$ — the update direction at step $t$, the direction of smallest norm with the largest first-order decrease of the loss.
> - $v$ — a candidate update direction.
> - $D$ — a positive definite matrix that defines a quadratic norm.

The size of a gradient is measured in the dual norm of $\lVert \cdot \rVert$, written with a star subscript on the norm symbol: it is the largest inner product with a vector of norm at most one.

## Remarks

- The minimizer $\Delta w_t$ need not be unique; any minimizer is a valid steepest descent update.
- For a quadratic norm $\lVert v \rVert_D = \sqrt{v^\top D v}$, with $D$ positive definite, the update coincides with [[Mirror descent|mirror descent]] with the potential $\tfrac{1}{2} w^\top D w$; for a general norm it does not, and the paper shows by example (the squared loss with the $\ell_{4/3}$ norm) that the limit then depends on the step size, and is not the point closest to the initialization even as the step size goes to zero (Example 5 of [[gunasekar2018characterizing]]).