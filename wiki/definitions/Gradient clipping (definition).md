---
type: definition
kind: procedure
aliases: [Norm clipping]
summary: A gradient step whose update is shortened to a fixed maximum length, by scaling the gradient down whenever its norm exceeds a threshold.
axis: algorithm
source: "[[koloskova2023revisiting]]"
locator: "Section 1, Eqs. (2) and (3)"
review: draft
---

**Gradient clipping** is the rule that replaces the gradient $g_t$ of the training objective $\mathcal{L}$ at the parameters $\theta_t$ by a vector of norm at most a threshold $c > 0$, and then takes an ordinary gradient step with it:

$$\theta_{t+1} = \theta_t - \eta \, \operatorname{clip}_c(g_t), \qquad \operatorname{clip}_c(g) = \min\left\{1, \frac{c}{\lVert g \rVert}\right\} g ,$$

where $\eta$ is the learning rate. A gradient whose norm is at most $c$ is left unchanged; a larger one keeps its direction and is scaled down to length $c$. The gradient may be the exact gradient $\nabla_\theta \mathcal{L}(\theta_t)$ or an estimate of it computed on a minibatch.

```quote
We focus on gradient descent methods with gradient clipping for solving (1). Given a clipping radius $c>0$, step-size $\eta>0$, and starting from a point $\mathbf{x}_{0}\in\mathbb{R}^{d}$ the gradient clipping algorithm performs the following iterations:

$\displaystyle\mathbf{x}_{t+1}=\mathbf{x}_{t}-\eta\mathbf{g}_{t}\,,$

with

$\displaystyle\mathbf{g}_{t}={\rm clip}_{c}(\nabla f_{\xi}(\mathbf{x}_{t}))\,,$

(2)

where $\mathbf{g}_{t}$ is a clipped stochastic gradient, and the clipping operator is defined as

$\displaystyle{\rm clip}_{c}(\mathbf{u})=\min\left(1,\frac{c}{\left\|\mathbf{u}\right\|}\right)\mathbf{u}\,,\qquad\text{for}\ \mathbf{u}\in\mathbb{R}^{d}.$

(3)
```

> [!notation]
> - $\operatorname{clip}_c$ — the clipping operator: the map that leaves a vector of norm at most $c$ unchanged and scales a longer one down to length $c$.
> - $c$ — the clipping threshold: the largest norm that a clipped update uses.
> - $g_t$ — the gradient of the training objective at step $t$, or an estimate of it computed on a minibatch.

## Remarks

- The source writes the parameters as `x`, the objective as `f`, the stochastic objective of a minibatch as `f_ξ`, and the clipping radius as `c`; this note writes $\theta$, $\mathcal{L}$ and $g_t$, as the [[Notation]] does, and keeps `c` for the threshold.
- Clipping the norm is not clipping the coordinates. [[pascanu2013difficulty]] describe an earlier proposal that clips each temporal component of a recurrent gradient when it exceeds a threshold in absolute value, and their own rule, which they call norm clipping, acts on the norm of the whole gradient and so keeps its direction.
- The step is a gradient step with a step size that depends on the gradient's norm: $\eta \min\{1, c/\lVert g_t \rVert\}$. [[pascanu2013difficulty]] describe it in the same way, as adapting the learning rate to the instantaneous gradient.
- A minibatch gradient is clipped after it is computed, so the vector that is clipped is an estimate of the full gradient; [[koloskova2023revisiting]] show that this makes the expected clipped direction differ from the clipped expected gradient, and the page [[Gradient clipping]] reports what follows from that.
