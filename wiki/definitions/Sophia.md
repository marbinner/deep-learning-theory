---
type: definition
kind: procedure
family: optimizer
aliases: [Second-order Clipped Stochastic Optimization]
summary: "A second-order optimizer that divides a moving average of the gradient by a moving average of a diagonal Hessian estimate and clips each coordinate of the update."
axis: algorithm
source: "[[liu2024sophia]]"
locator: "Algorithm 3 and Section 2.2"
order: second
adaptive: yes
momentum: moving-average
decoupled-weight-decay: yes
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**Sophia** (Second-order Clipped Stochastic Optimization) is a second-order optimizer that pre-conditions the moving average of the gradient by a moving average of a diagonal estimate of the Hessian of the loss, and clips each coordinate of the resulting step. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], it keeps the two moving averages

$$\mu_t = \beta_1 \mu_{t-1} + (1 - \beta_1) g_t, \qquad h_t = \begin{cases} \beta_2 h_{t-k} + (1 - \beta_2) \hat h_t, & t \bmod k = 1, \\ h_{t-1}, & \text{otherwise}, \end{cases}$$

where $\hat h_t$ estimates the diagonal of the Hessian of the mini-batch loss and is computed only every $k$ steps. At every step it applies the weight decay to the parameters directly, $\theta_t \leftarrow \theta_t - \eta_t \lambda \theta_t$, and then takes the step

$$\theta_{t+1} = \theta_t - \eta_t \min\Bigl\{\max\Bigl\{\frac{\mu_t}{\max\{\gamma h_t, \varepsilon\}}, -1\Bigr\}, 1\Bigr\},$$

where all operations act coordinate-wise: each coordinate of the pre-conditioned update is shortened to at most one in absolute value, so that the step is at most $\eta_t$ in every coordinate.

> [!notation]
> - $\mu_t$ — the moving average of the gradients.
> - $h_t$ — the moving average of the diagonal Hessian estimates.
> - $\hat h_t$ — the estimate of the diagonal of the Hessian of the mini-batch loss at step $t$.
> - $\beta_1$ — the decay rate of the moving average of the gradients.
> - $\beta_2$ — the decay rate of the moving average of the diagonal Hessian.
> - $\gamma$ — the scale of the diagonal Hessian in the denominator of the update.
> - $\varepsilon$ — the small constant that keeps the denominator away from zero.

```quote
We use $\theta_{t}$ to denote the parameter at time step $t$. [...] Let $m_{t}$ be the EMA of gradients, $m_{t}\leftarrow\beta_{1}m_{t-1}+(1-\beta_{1})g_{t}$, which is the numerator of the update. [...] Inspired by the EMA of moments of gradients in Adam, we also denoise the diagonal Hessian estimates with EMA across iterations. We update the EMA every $k$ steps, resulting in the following update rule for the diagonal Hessian estimate:

$\displaystyle h_{t}=\beta_{2}h_{t-k}+(1-\beta_{2})\hat{h}_{t}\ \textup{ if }t\ \mathrm{mod}\ k=1;\textup{ else }h_{t}=h_{t-1}\,.$

[...] For a clipping threshold $\rho>0$, let the clipping function be $\textup{clip}(z,\rho)=\max\{\min\{z,\rho\},-\rho\}$ where all operations are applied coordinate-wise. The update rule is written as:

$\displaystyle\theta_{t+1}\leftarrow\theta_{t}-\eta_{t}\cdot\textup{clip}(m_{t}/\max\{\gamma\cdot h_{t},\epsilon\},1),$

where $\epsilon>0$ is a very small constant to avoid dividing by $0$.
```

## Remarks

- The source writes the moving average of the gradients as `m_t`; this note writes $\mu_t$, because $m$ is the width in the wiki's notation, and keeps `h_t` for the moving average of the diagonal Hessian.
- The source writes the clipping function as `clip(z, ρ) = max{min{z, ρ}, −ρ}`, and the update of Algorithm 3 as `θ_{t+1} ← θ_t − η_t · clip(m_t / max{γ · h_t, ε}, 1)`; this note writes the same function with $\min$ and $\max$.
- The estimate of the diagonal Hessian is one of two that the source gives: Hutchinson's unbiased estimator, which draws a Gaussian vector and returns its entrywise product with a Hessian-vector product, and the Gauss-Newton-Bartlett estimator, which resamples the labels of a mini-batch and returns the batch size times the entrywise square of the gradient of the loss on those labels (Section 2.3). The source calls the optimizer with the first Sophia-H and with the second Sophia-G.
- The source estimates the diagonal Hessian every $k = 10$ steps in its experiments, with $\beta_1 = 0.96$, $\beta_2 = 0.99$, $\varepsilon = 10^{-12}$, $\gamma = 0.01$ for Sophia-H and $\gamma = 0.05$ for Sophia-G (Section 3.1).
- The weight decay is applied to the parameters before the clipped update, not added to the gradient, which is what makes it decoupled.
- The source's theoretical analysis is of a deterministic version that uses the full Hessian as the pre-conditioner on a strictly convex loss, and it proves a runtime bound that does not depend on the condition number (Theorem 4.3); the diagonal pre-conditioner of the algorithm is not covered by it.
