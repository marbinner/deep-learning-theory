---
type: assumption
aliases: [Square-summable step sizes]
summary: The step sizes of stochastic gradient descent have a divergent sum and square-summable squares, so they fall to zero while their total weight grows without bound.
axis: algorithm
source: "[[bottou2018optimization]]"
locator: "Eq. (4.19)"
review: draft
---

The step sizes $\eta_t$ of [[Stochastic gradient descent (definition)|stochastic gradient descent]] satisfy

$$\sum_{t=0}^{\infty} \eta_t = \infty \qquad \text{and} \qquad \sum_{t=0}^{\infty} \eta_t^2 < \infty .$$

The squares are summable, so the step size tends to zero, and the sum diverges, so the accumulated weight of the steps grows without bound. The source calls these the stepsize requirements of Robbins and Monro.

```quote
In fact, these conclusions can be obtained in a more rigorous manner that also allows more flexibility in the choice of stepsize sequence. The following result harks back to the seminal work of Robbins and Monro [130], where the stepsize requirement takes the form

$$\sum_{k=1}^{\infty}\alpha_{k}=\infty\ \ \text{and}\ \ \sum_{k=1}^{\infty}\alpha_{k}^{2}<\infty.$$

(4.19)
```

## Remarks

- The source writes the step sizes `α_k` and indexes them from $1$; this note writes $\eta_t$ and indexes them from $0$.
- The two conditions rule out a constant step size, whose squares do not sum, and a step size that decays so fast that the sum of the step sizes stays finite.
- [[Step sizes decreasing as the inverse square root of the step]] does not meet this condition, since the sum of its squares diverges.
