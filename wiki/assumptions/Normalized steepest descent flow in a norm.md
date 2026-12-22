---
type: assumption
summary: Training follows normalized steepest descent in a fixed norm with infinitesimal steps, and the learning rate has an infinite integral over time.
axis: algorithm
source: "[[gronich2026implicit]]"
locator: "Section 2.2, Eq. (3), and Theorem 3.1"
review: draft
---

Fix a norm $\lVert \cdot \rVert$ on the parameters. Training follows **normalized steepest descent flow** in this norm: for almost every time $t$,

$$\dot\theta_t \in \eta(t) \, \arg\min_{\lVert v \rVert = 1} \, \langle v, g_t \rangle , \qquad g_t \in \partial \mathcal{L}(\theta_t) ,$$

where $\partial \mathcal{L}$ is the Clarke subdifferential, which holds only the gradient where the loss is differentiable. The velocity has length $\eta(t)$ and is the direction of unit length that lowers the loss fastest. The learning rate is positive and $\int_0^\infty \eta(t) \, \mathrm{d}t = \infty$.

> [!notation]
> - $g_t$ — the gradient of the training loss at time $t$, or an element of its Clarke subdifferential.
> - $v$ — a candidate direction of unit length.

```quote
We study the infinitesimal step size (flow) limit of the optimization trajectories. We define steepest descent and its normalized variant in the general case of a subdifferentiable model $f$, allowing for a learning rate schedule $\eta(t)>0$, as follows: [...] We note that in the flow regime, normalization of the update and the addition of the LR schedule $\eta(t)$ do not affect the trajectories in parameter space (but rather the traversal speed only)
```

## Remarks

- The path in parameter space is the same as that of steepest descent flow without the normalization; only the speed differs. With the Euclidean norm it is the path of [[Gradient flow (definition)|gradient flow]], and with the $\ell_\infty$ norm that of [[Sign descent (definition)|sign descent]] with infinitesimal steps.
- [[Steepest descent in a norm]] is the same rule with steps of finite size and no normalization.
