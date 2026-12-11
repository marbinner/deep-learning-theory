---
type: definition
kind: procedure
family: optimizer
summary: "An adaptive stochastic optimizer that divides the step in each coordinate by the square root of a moving average of that coordinate's recent squared gradients."
axis: algorithm
source: "[[hintonrmsprop]]"
locator: "Lecture 6e, the slide rmsprop: A mini-batch version of rprop"
order: first
adaptive: yes
momentum: none
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: preconditioned
review: draft
---

**RMSProp** is an adaptive stochastic optimizer, a mini-batch version of rprop, that divides the step for each weight by the square root of a moving average of that weight's recent squared gradients. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], it keeps for each weight the average

$$v_t = 0.9 \, v_{t-1} + 0.1 \, g_t^2,$$

where the square acts on each coordinate, and updates the parameters by

$$\theta_t = \theta_{t-1} - \eta \, \frac{g_t}{\sqrt{v_t}},$$

where $\eta$ is the learning rate, and the square root and the division act on each coordinate.

> [!notation]
> - $v_t$ — the moving average of the squared gradient for a weight at step $t$.

```quote
rmsprop: Keep a moving average of the squared gradient for each weight [...] Dividing the gradient by $\sqrt{\mathrm{MeanSquare}(w, t)}$ makes the learning work much better (Tijmen Tieleman, unpublished).
```

## Remarks

- The source writes the average as `MeanSquare(w, t)` and the gradient as `∂E/∂w`, and fixes the decay at 0.9; this note keeps those values. It gives no initialization for the average and no small constant in the denominator, so the note declares neither.
- The source's rule has no weight decay term, so the entry records no decoupled weight decay.
- The source presents RMSProp as a mini-batch version of rprop: rprop is equivalent to dividing the gradient by its size, and RMSProp replaces that size by the square root of a moving average of the squared gradient so that the divisor changes slowly from one mini-batch to the next.
- The source reports that combining RMSProp with standard momentum does not help as much as momentum normally does, and that it needs more investigation; this note is the rule without momentum.
