---
type: assumption
aliases: [Sufficiently small learning rate, Small enough learning rate]
summary: The learning rate is the same at every step and lies below a bound that the result gives.
axis: algorithm
review: draft
---

The learning rate $\eta$ is the same at every step of training and is small enough: it lies below a bound that depends on the training objective, and that a result under this condition states or says to exist.

## Remarks

- For [[Gradient descent (definition)|gradient descent]] on an objective whose gradient is Lipschitz, the objective decreases at every step when the learning rate is below two over the Lipschitz constant.
- The condition leaves out what training does at larger learning rates, which is the subject of the [[Edge of stability]].
