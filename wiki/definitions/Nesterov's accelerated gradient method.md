---
type: definition
kind: procedure
summary: The accelerated first-order method that keeps a sequence of extrapolated points and steps against the gradient at them, with weights that make the rate O(1/T^2) on a smooth convex objective.
axis: algorithm
source: "[[li2023convex]]"
locator: "Algorithm 1"
review: draft
---

**Nesterov's accelerated gradient method** on an objective $\mathcal{L}$ starts from $\theta_0$, a step size $\eta$ and the weights $P_0 = 0$, $A_0 = 1/\eta$, and iterates

$$P_{t+1} = P_t + \tfrac{1}{2}\bigl(1 + \sqrt{4 P_t + 1}\bigr), \qquad A_{t+1} = P_{t+1} + 1/\eta ,$$

$$\tilde\theta_t = \theta_t + \bigl(1 - A_t / A_{t+1}\bigr)(z_t - \theta_t), \qquad \theta_{t+1} = \tilde\theta_t - \eta \, \nabla_\theta \mathcal{L}(\tilde\theta_t),$$

$$z_{t+1} = z_t - \eta (A_{t+1} - A_t) \, \nabla_\theta \mathcal{L}(\tilde\theta_t) ,$$

with $z_0 = \theta_0$ and $P_0 = 0$. The iterate at which the objective is read is $\theta_{t}$; the sequence $z_t$ accumulates the weighted sum of the gradients and the ratio $A_t / A_{t+1}$ sets how far the extrapolation point $\tilde\theta_t$ lies ahead of $\theta_t$.

```quote
0:

A convex and $\ell$-smooth function $f$, stepsize $\eta$, initial point $x_{0}$

1:

Initialize $z_{0}=x_{0}$, $B_{0}=0$, and $A_{0}=1/\eta$.

2:

for $t=0,...$ do

3:

$B_{t+1}=B_{t}+\frac{1}{2}\left(1+\sqrt{4B_{t}+1}\right)$

4:

$A_{t+1}=B_{t+1}+1/\eta$

[...]

5:

$y_{t}=x_{t}+(1-{A_{t}}/{A_{t+1}})(z_{t}-x_{t})$

6:

$x_{t+1}=y_{t}-\eta\nabla f(y_{t})$

7:

$z_{t+1}=z_{t}-\eta(A_{t+1}-A_{t})\nabla f(y_{t})$
```

> [!notation]
> - $A_t$, $P_t$ — the two weights of the method: $P$ grows by about half an integer each step, and $A$ is $P$ plus the reciprocal of the step size; the source writes these `B_t` and `A_t`.
> - $\tilde\theta_t$ — the extrapolated point at which the gradient of the step is taken: the source writes it `y_t`.
> - $z_t$ — the accumulated sequence of the method, updated by the gradients weighted by the increments of $A$.
> - $\varepsilon$ — the accuracy sought: the smallest sub-optimality gap that the method is required to reach.

## Remarks

- The source writes the parameters `x`, the extrapolated point `y_t`, the accumulated sequence `z` and the weights `A_t`, `B_t`; this note writes $\theta$ and $\tilde\theta_t$, as the [[Notation]] does.
- The only difference from the classical method is line 4: the classical method sets $A_{t+1} = B_{t+1}$, and the source's Algorithm 1 adds the reciprocal of the step size to it. The source says this is the only difference and that it is what its analysis needs (its Section 4.2).
- On a convex objective with a Lipschitz gradient the classical method reaches an $\varepsilon$-sub-optimal point in $O(1/\sqrt{\varepsilon})$ gradient evaluations, which is optimal among gradient methods; [[Gradient descent converges at the classical rate on a sub-quadratically smooth objective]] and the accelerated theorem of the same source are about step sizes chosen from the constants of the objective.
- The method needs exact gradients: the source states it for the deterministic case, and its stochastic results are for [[Stochastic gradient descent (definition)|stochastic gradient descent]] and not for an accelerated version of it.
