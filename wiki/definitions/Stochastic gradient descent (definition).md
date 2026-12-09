---
type: definition
kind: procedure
aliases: [SGD (definition)]
summary: The iteration that moves the parameters against the average gradient of the loss on a batch of training examples, in place of the whole training sample.
axis: algorithm
review: draft
---

**Stochastic gradient descent** (SGD) starts from parameters $\theta_0$ and iterates

$$\theta_t = \theta_{t-1} - \eta_t \, g_t, \qquad g_t = \frac{1}{B} \sum_{i} \nabla_\theta \, \ell\bigl(f(x_i; \theta_{t-1}), y_i\bigr),$$

where the sum is over a batch of $B$ training examples that is drawn anew at every step, and $\eta_t$ is the learning rate at step $t$.

> [!notation]
> - $g_t$ — the stochastic gradient at step $t$: the average gradient of the loss on the batch.

## Remarks

How the batch is drawn, whether the learning rate changes with $t$, and whether momentum is added differ from one use to the next: a result that depends on any of them says which it means. With the whole training sample as the batch at every step, the iteration is [[Gradient descent (definition)|gradient descent]].
