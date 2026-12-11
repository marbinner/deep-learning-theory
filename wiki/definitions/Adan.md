---
type: definition
kind: procedure
family: optimizer
summary: A stochastic adaptive optimizer that averages the gradient together with its difference from the previous step, in the manner of Nesterov momentum, and applies weight decay outside the gradient step.
axis: algorithm
source: "[[xie2022adan]]"
locator: "Abstract and Algorithm 1"
order: first
adaptive: yes
momentum: nesterov
decoupled-weight-decay: yes
state-per-parameter: 4
update-geometry: preconditioned
review: draft
---

**Adan** (adaptive Nesterov momentum) is a stochastic first-order optimizer that estimates the Nesterov momentum of the gradient and divides the step in each coordinate by the square root of a running second moment of the Nesterov-adjusted gradient, with the weight decay applied outside the gradient step. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], momentum coefficients $\beta_1, \beta_2, \beta_3 \in [0, 1]$, a step size $\eta > 0$, a stability constant $\xi > 0$, and a weight decay $\lambda_t \ge 0$ at step $t$, it keeps the running averages $\mu_t$, $\omega_t$ and $\nu_t$ and iterates, with $g_{t-1}$ the gradient of the preceding step,

$$\mu_t = (1 - \beta_1)\mu_{t-1} + \beta_1 g_t, \qquad \omega_t = (1 - \beta_2)\omega_{t-1} + \beta_2 (g_t - g_{t-1}),$$

$$\nu_t = (1 - \beta_3)\nu_{t-1} + \beta_3 \bigl(g_t + (1 - \beta_2)(g_t - g_{t-1})\bigr)^2,$$

$$\theta_t = \frac{1}{1 + \lambda_t \eta}\Bigl(\theta_{t-1} - \frac{\eta}{\sqrt{\nu_t} + \xi} \circ \bigl(\mu_t + (1 - \beta_2)\omega_t\bigr)\Bigr),$$

where the square, the square root, the division and the product $\circ$ act on each coordinate.

> [!notation]
> - $\mu_t$ — the running average of the gradient.
> - $\omega_t$ — the running average of the difference between consecutive gradients.
> - $\nu_t$ — the running average of the entrywise square of the Nesterov-adjusted gradient.
> - $\beta_1$ — the weight of the new gradient in the average of the gradient.
> - $\beta_2$ — the weight of the new gradient difference in its average.
> - $\beta_3$ — the weight of the new squared Nesterov-adjusted gradient in its average.
> - $\xi$ — the constant that keeps the denominator away from zero.

```quote
To relieve this issue and consistently improve the model training speed across deep networks, we propose the ADAptive Nesterov momentum algorithm, Adan for short.
Adan first reformulates the vanilla Nesterov acceleration to develop a new Nesterov momentum estimation (NME) method, which avoids the extra overhead of computing gradient at the extrapolation point.
Then Adan adopts NME to estimate the gradient’s first- and second-order moments in adaptive gradient algorithms for convergence acceleration.
```

## Remarks

- The source writes the two averages as `m_k` and `v_k` and the second moment as `n_k`; its `v_k` is the average of the gradient difference, which is $\omega_t$ here, and its `n_k` is $\nu_t$. It writes the momentum coefficients as `β_1`, `β_2`, `β_3`, the stability constant as `ε` and the weight decay at step $k$ as `λ_k`.
- Algorithm 1 as printed has no bias correction. The paper says that it uses the de-bias strategy of Adam-type optimizers for Adan (Appendix B-D), so the averages are corrected for their start before they are used.
- The optimizer keeps four tensors of the size of the parameters: the two averages $\mu_t$ and $\omega_t$, the second moment $\nu_t$, and the gradient $g_{t-1}$ of the preceding step, which the update needs for the difference $g_t - g_{t-1}$.
- The step is a diagonal preconditioning: each coordinate is divided by the square root of its own second moment, as in [[Adam]], and the weight decay is divided out by $1 + \lambda_t \eta$ after the step, which the source derives from a proximal view of the $\ell_2$ penalty (Section III-B).
- The paper resets the momentum terms when a restart condition holds, to stabilize training. It states in Section III-B and Appendix B-D that it does not use the restart in its experiments except in Table XXII, and in Appendix B-E4 that it does not use it except in Table XX and Table XXII; the analysis of Theorem 2 uses it.
- For its remaining experiments the paper sets $\beta_1 = 0.02$, $\beta_2 = 0.08$ and $\beta_3 = 0.01$, with weight decay $0.02$ unless noted otherwise (Appendix B-D); two experiments note otherwise, BERT fine-tuning with $\beta_2 = 0.01$ and weight decay $0.01$ (Section V-B2) and Transformer-XL with $\beta_1 = \beta_2 = 0.1$ and $\beta_3 = 0.001$ (Section V-B4).
