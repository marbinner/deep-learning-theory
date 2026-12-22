---
type: assumption
summary: "The loss of every batch is a quadratic function of the position along one fixed direction, with its critical point in the same place for all batches and a curvature that differs from batch to batch."
axis: objective
source: "[[ziyin2023type]]"
locator: "Section 4.2, Equation (5)"
review: draft
---

There are a unit vector $\nu$ and a point $\theta^\star$ in $\mathbb{R}^p$ such that the loss of every batch is, up to a constant, $\frac12\kappa\,\bigl(\nu^\top(\theta-\theta^\star)\bigr)^2$. Only the number $\kappa$ depends on the batch, and it can have either sign. So $\theta^\star$ is a critical point of the loss of every batch, and the gradient noise vanishes there.

```quote
An analytically solvable case is when the dynamics lie in a 1d manifold. Let $\hat{H}(x)=h(x)nn^{T}$ is rank-$1$ for a random scalar function $h(x)$, and a fixed unit vector $n$ for all data points $x$.
```

> [!notation]
> - $\nu$ — the one direction along which the loss changes.
> - $\theta^\star$ — a common critical point of the losses of all batches.
> - $\kappa$ — the curvature of the loss of a batch along $\nu$, a random number.

## Remarks

- The condition holds to second order near a set with one normal direction that every minibatch step preserves: there the gradient of every example has no part across the set, and its size across the set grows in proportion to the distance. In a network the curvature can also depend on the position along the set, which the condition rules out.
- The source states the condition for the matrix of second derivatives in the linearized algorithm. With the quadratic loss written here, that linear algorithm is exact.
