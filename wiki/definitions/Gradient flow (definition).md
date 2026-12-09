---
type: definition
kind: procedure
summary: Gradient descent in continuous time, in which the parameters move against the gradient of the training objective at every instant.
axis: algorithm
source: "[[lyu2020gradient]]"
locator: "Section 3"
review: draft
---

**Gradient flow** on a training objective $\mathcal{L}$ starts from parameters $\theta_0$ and follows

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -\nabla_\theta \mathcal{L}(\theta_t), \qquad t \ge 0 .$$

```quote
Gradient flow can be seen as gradient descent with infinitesimal step size. In this model, ${\bm{\theta}}$ changes continuously with time, and the trajectory of parameter ${\bm{\theta}}$ during training is an arc ${\bm{\theta}}:[0,+\infty)\to\mathbb{R}^{d},t\mapsto{\bm{\theta}}(t)$ that satisfies the differential inclusion $\frac{d{\bm{\theta}}(t)}{dt}\in-\partial^{\circ}\mathcal{L}({\bm{\theta}}(t))$ for a.e. $t\geq 0$.
```

## Remarks

- It is [[Gradient descent (definition)|gradient descent]] with a learning rate that goes to zero, when time is counted as the number of steps times the learning rate. There is no learning rate to choose.
- Where the objective is not differentiable, as with ReLU activations, the source replaces the gradient by Clarke's subdifferential and the equation by an inclusion that holds at almost every time. For a continuously differentiable objective this is the equation above.
