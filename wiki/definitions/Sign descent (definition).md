---
type: definition
aliases: [signSGD, Sign gradient descent, Signed gradient descent]
kind: procedure
family: optimizer
order: first
adaptive: no
momentum: none
decoupled-weight-decay: no
state-per-parameter: 0
update-geometry: sign
summary: The update that moves every parameter by the same step in the direction of the sign of its gradient coordinate.
axis: algorithm
source: "[[safaryan2021stochastic]]"
locator: "Algorithm 1"
review: draft
---

**Sign descent** starts from parameters $\theta_0$ and iterates

$$\theta_{t+1} = \theta_t - \eta_t \operatorname{sign}(\hat g_t), \qquad t = 0, 1, 2, \dots,$$

where $\hat g_t$ is a stochastic estimate of the gradient $\nabla_\theta \mathcal{L}(\theta_t)$, $\eta_t > 0$ is the step size, and the sign acts on each coordinate:

$$\operatorname{sign}(a)_i = \begin{cases} +1 & \text{if } a_i > 0, \\ 0 & \text{if } a_i = 0, \\ -1 & \text{if } a_i < 0 . \end{cases}$$

The step has length $\eta_t$ in every coordinate and its direction is the orthant of the gradient, so the size of the gradient disappears from the update. The source calls the algorithm signSGD; the momentum version, which takes the sign of a running average of the gradients, is Signum in [[bernstein2018signsgd]] and m-SSD in [[balles2018dissecting]].

```quote
1:

Input: step size $\gamma_{k}$, current point $x_{k}$

2:

$\hat{g}_{k}\leftarrow\textrm{StochasticGradient}(f,x_{k})$

3:

Option 1: $x_{k+1}=x_{k}-\gamma_{k}\sign\hat{g}_{k}$

4:

Option 2: $x_{k+1}=\argmin\{f(x_{k}),f(x_{k}-\gamma_{k}\sign\hat{g}_{k})\}$

Algorithm 1 signSGD
```

> [!notation]
> - $\hat g_t$ — the stochastic estimate of the gradient at step $t$.
> - $a$ — a real number whose sign is taken.
> - $\operatorname{sign}$ — the sign of a real number: one for a positive number, zero for zero and minus one for a negative number.
## Remarks

- The source writes the step size as `\gamma_k`, the parameters as `x_k` and the stochastic gradient as `\hat{g}_k`; this note writes $\eta_t$, $\theta_t$ and $\hat g_t$, as the [[Notation]] does. The source's sign of zero is zero; [[balles2018dissecting]] instead set $\operatorname{sign}(0)=1$ to avoid a separate case in their theory.
- The definition is the algorithm, not a claim about it: whether the iteration converges depends on the objective, the noise and the step sizes, and the results on this page state the conditions under which it does.
- The update is the steepest descent step in the $\ell_\infty$ norm, as [[bernstein2018signsgd]] note (Section 2), and it is the limit of [[Adam]] when the two decay rates and the constant in its denominator go to zero.
