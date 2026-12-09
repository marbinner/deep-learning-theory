---
type: definition
kind: procedure
summary: The iteration that moves the parameters against the gradient of the training objective on the whole training sample, by a step proportional to the learning rate.
axis: algorithm
review: draft
---

**Gradient descent** on a training objective $\mathcal{L}$ starts from parameters $\theta_0$ and iterates

$$\theta_t = \theta_{t-1} - \eta \, \nabla_\theta \mathcal{L}(\theta_{t-1}), \qquad t = 1, 2, 3, \dots,$$

with a learning rate $\eta > 0$. The gradient is that of the objective on the whole training sample, so the iterates are determined by $\theta_0$, $\eta$ and the sample.

## Remarks

- A bound on the learning rate and the number of steps are part of the algorithm: a result that needs either states it.
- On the least squares loss $\frac{1}{2} \lVert y - X\theta \rVert^2$ the iteration is $\theta_t = \theta_{t-1} + \eta \, X^\top (y - X\theta_{t-1})$, the form that Proposition 1 of [[hastie2022surprises]] gives it.
