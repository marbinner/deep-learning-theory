---
type: definition
kind: procedure
family: optimizer
summary: Adam with Nesterov momentum, whose step uses the bias-corrected first moment of the next step together with the bias-corrected current gradient.
aliases: [Nesterov-accelerated adaptive moment estimation]
axis: algorithm
source: "[[Dozat 2016]]"
locator: "Section 3.2 and Algorithm 8"
variant-of: "[[Adam]]"
built-from: "[[Nesterov momentum]]"
order: first
adaptive: yes
momentum: nesterov
decoupled-weight-decay: no
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**NAdam** (Nesterov-accelerated adaptive moment estimation) is [[Adam]] whose step takes the direction of [[Nesterov momentum|Nesterov's accelerated gradient]] in place of the bias-corrected decayed average of the gradient. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], and the decay rates $\beta_1, \beta_2 \in [0, 1)$, the learning rate $\eta > 0$ and the constant $\xi > 0$ of [[Adam]], it starts from $\mu_0 = \nu_0 = 0$ and iterates

$$\mu_t = \beta_1 \, \mu_{t-1} + (1 - \beta_1) \, g_t, \qquad \nu_t = \beta_2 \, \nu_{t-1} + (1 - \beta_2) \, g_t^2,$$

$$\tilde\mu_t = \frac{(1 - \beta_1) \, g_t}{1 - \beta_1^t} + \frac{\beta_1 \, \mu_t}{1 - \beta_1^{t+1}}, \qquad \theta_t = \theta_{t-1} - \eta \, \frac{\tilde\mu_t}{\sqrt{\nu_t / (1 - \beta_2^t)} + \xi},$$

where the square, the square root and the division act on each coordinate. The direction $\tilde\mu_t$ adds the gradient corrected for the bias of its start at zero, $g_t / (1 - \beta_1^t)$, to the first moment corrected for the *next* step, $\mu_t / (1 - \beta_1^{t+1})$, so the step uses the momentum vector that the following step would use, which is what Nesterov's accelerated gradient does to plain momentum.

> [!notation]
> - $\mu_t$ — the running average of the gradient, as in [[Adam]].
> - $\nu_t$ — the running average of the entrywise square of the gradient, as in [[Adam]].
> - $\tilde\mu_t$ — the Nesterov-accelerated direction at step $t$: the bias-corrected current gradient plus the bias-corrected first moment of the next step.

```quote
All that's left is to determine how to include the initialization bias correction terms, taking into consideration that $g_t$ comes from the current timestep but $m_t$ comes from the subsequent timestep. This gives us the following, final form of the Nesterov-accelerated adaptive moment estimation (Nadam) algorithm.
```

## Remarks

- The source writes the decay rates as `µ` and `ν`, the two averages as `m_t` and `n_t`, the direction as `¯m_t`, the bias-corrected forms as `ĝ_t`, `m̂_t` and `n̂_t`, the learning rate as `η` and the constant as `ε`; the wiki writes $\beta_1$, $\beta_2$, $\mu_t$, $\nu_t$, $\tilde\mu_t$ and $\xi$, as in [[Adam]].
- The source parameterizes the first-moment rate by the step, because momentum is most effective with a warm-up schedule, and then divides by one minus the product of the rates over the steps so far; its Algorithm 8 uses the constant rate in the update of the first average and the scheduled rate in the correction and in the direction. The formula above takes the rate constant throughout, which is the source's algorithm with the schedule removed.
- The replacement that makes the Nesterov step possible is in the source's derivation and not in its Algorithm 8: the second-moment estimate of the current step is replaced by that of the preceding step in the first term of the update, since the current one depends on the gradient. The source says this costs little accuracy because the second-moment rate is normally above 0.9.
- The algorithm keeps two tensors the size of the parameters, the two averages; the direction is computed from them and is not stored.
