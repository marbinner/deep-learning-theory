---
type: assumption
summary: Training follows Adam with infinitesimal steps, no constant in the denominator, a non-increasing learning rate, and an average of the squared gradient that is at least as slow as that of the gradient.
axis: algorithm
source: "[[gronich2026implicit]]"
locator: "Section 2.2, Eqs. (4), (7) and (8), and Section 2.3, (LR-Adam)"
review: draft
---

Two exponential moving averages follow the gradient $g_t$ and its entrywise square, and the parameters move along their ratio, entry by entry:

$$\dot\mu_t = c_1 (g_t - \mu_t), \quad \dot\nu_t = c_2 (g_t^2 - \nu_t), \quad \mu_0 = \nu_0 = 0, \qquad \dot\theta_t = - \eta(t) \, \frac{\mu_t / (1 - \mathrm{e}^{-c_1 t})}{\sqrt{\nu_t / (1 - \mathrm{e}^{-c_2 t})}} .$$

The rates satisfy $c_1 \ge c_2 > 0$, which corresponds to $\beta_1 \le \beta_2$ in the discrete optimizer. The learning rate $\eta(t)$ is positive and does not increase. The denominator has no added constant.

> [!notation]
> - $g_t$ — the gradient of the training loss at time $t$, or an element of its Clarke subdifferential.
> - $\mu_t$ — the exponential moving average of the gradient.
> - $\nu_t$ — the exponential moving average of the entrywise square of the gradient.
> - $c_1$ — the rate of the moving average of the gradient.
> - $c_2$ — the rate of the moving average of the squared gradient.
> - $\beta_1$, $\beta_2$ — the decay rates of the two averages in the discrete optimizer.

```quote
Following Zhang et al. (2024); Fan et al. (2025); Baek et al. (2025); Xie and Li (2024), we consider Adam without the stability constant, since such a constant dominates $\mathbf{v}_{t}$ in asymptotic analysis, contrary to the typical situation in practice where the stability constant is negligible throughout the trajectory.
```

## Remarks

- [[Adam]] as it is used has a small constant in the denominator and takes finite steps. The constant is not a detail in a statement about infinite time. On separable data the gradient tends to zero, so any fixed constant is in the end larger than the average of the squared gradient, and the update becomes that of gradient descent with momentum.
- The condition describes a run in which the gradients stay far above the constant.
