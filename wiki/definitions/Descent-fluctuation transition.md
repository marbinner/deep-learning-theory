---
type: definition
kind: property
summary: The passage of an SGD trajectory from a descent phase, in which the mean follows gradient flow, to a fluctuation phase, in which the covariance stops shrinking.
source: "[[li2017stochastic]]"
locator: "Section 3.2"
review: draft
---

In stochastic gradient descent with a small learning rate, there is generally a transition between a descent regime and a fluctuating regime. In the first, the mean of the iterates follows gradient flow and the distance to the minimum falls. In the second, when the steady state of the covariance is asymptotically stable, the covariance reaches a value of the order of the learning rate times the gradient noise covariance divided by the Hessian, and the fluctuations do not shrink further. The **descent-fluctuation transition** is the passage from the first regime to the second.

```quote
It is then possible to deduce the dynamics of the SGD. For example, there is generally a transition between descent and fluctuating regimes. $S_{t}$ has a steady state (assuming it is asymptotically stable) with $|S_{\infty}|\sim|\Sigma_{\infty}|/|H_{\infty}|$. This means that one should expect a fluctuating regime where the covariance of the SGD is of order $\mathcal{O}(\eta|\Sigma_{\infty}|/|H_{\infty}|)$. Preceding this fluctuating regime is a descent regime governed by the gradient flow.
```

## Remarks

- The source writes the covariance of the fluctuation process as `S_t` and the gradient noise covariance as `Sigma`; the latter is the gradient noise covariance here.
- The transition is a property of the trajectory of the iteration at a small learning rate, not of its endpoint: the fluctuation phase is a steady covariance, not a minimum of the loss.
- The transition time is where the standard deviation of the iterates equals the distance of their mean from the optimum, and the source computes it exactly in its one-dimensional example.
