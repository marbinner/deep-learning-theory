---
type: definition
kind: procedure
family: optimizer
summary: A framework that adds variance reduction to a preconditioned gradient method through a scaled recursive correction of the gradient, applied by an adaptive base such as AdamW.
axis: algorithm
source: "[[yuan2024mars]]"
locator: "Algorithm 1 and Section 3.1"
momentum: moving-average
update-geometry: preconditioned
review: draft
---

**MARS** (Make vAriance Reduction Shine) is a framework that combines variance reduction with a preconditioned gradient method, instantiated most concretely on [[AdamW]]. It replaces the plain gradient in the momentum by a corrected estimator whose correction uses the difference of two gradients taken at the same parameter but from two consecutive batches, which cancels common noise. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], $\beta_1$ the momentum parameter, which the paper takes positive where it recalls the STORM momentum of Cutkosky and Orabona (2019), and $\gamma_t$ the strength of the variance reduction, which the paper sets between $0$ and $1$ in practice, it starts from $u_0 = 0$ and, at each step, forms the corrected gradient estimator

$$c_t = g_t + \gamma_t \, \frac{\beta_1}{1 - \beta_1} \, (g_t - g_{t-1}),$$

clips it by its norm to at most $1$, and takes the variance-reduced momentum as an exponential moving average of the clipped estimator,

$$u_t = \beta_1 \, u_{t-1} + (1 - \beta_1) \, \mathrm{clip}(c_t),$$

then updates the parameters by a preconditioned step in which the preconditioner $P_t$ is chosen by the base method — in [[AdamW]] the diagonal preconditioner $\operatorname{diag}(\sqrt{\hat v_t} + \varepsilon)$, the square root of the bias-corrected second moment plus a small constant.

> [!notation]
> - $c_t$ — the corrected gradient estimator: the stochastic gradient plus a scaled difference of consecutive gradients.
> - $u_t$ — the variance-reduced momentum: an exponential moving average of the clipped corrected estimator.
> - $\gamma_t$ — the strength of the variance reduction: it scales the gradient-correction term.
> - $P_t$ — the preconditioner of the step, chosen by the base method.
> - $\hat v_t$ — the bias-corrected second moment of the gradient in the diagonal preconditioner of [[AdamW]].
> - $\varepsilon$ — the small constant added to the diagonal preconditioner of [[AdamW]].
> - $\zeta_{t}$ — the data batch drawn at step $t$.
> - $s$ — the offset of the step-size schedule $\eta_t=(s+t)^{-1/3}$ of Theorem B.6.
> - $\rho$ — the lower bound on the preconditioner of Assumption B.3.
> - $c_0$ — the constant of the schedule $\beta_{1,t+1}=1-c_0\eta_t^2$ of Theorem B.6.
> - $\beta$ — one of the two decay rates of the momentum and of the squared gradient, as in Theorem B.6.
> - $T$ — the number of steps.
> - $D$ — the bound on the parameters that the convergence analysis assumes: $\lVert x_t \rVert_2 \le D$.
> - $\mathrm{clip}(c)$ — the gradient estimator $c$ rescaled to norm at most $1$: $c / \lVert c \rVert_2$ when $\lVert c \rVert_2 > 1$, and $c$ otherwise.

```quote
After the gradient clipping, the VR momentum $\mathbf{m}_{t}$ can be calculated as the EMA of $\widetilde{\mathbf{c}}_{t}$. The resulting MARS algorithm is summarized in Algorithm 1. [...] for $t=1,$ to $n$ do Sample $\bm{\xi}_{t}$ and let $\mathbf{c}_{t}=\nabla f(\mathbf{x}_{t},\bm{\xi}_{t})+\gamma_{t}\frac{\beta_{1}}{1-\beta_{1}}\big(\nabla f(\mathbf{x}_{t},\bm{\xi}_{t})-\nabla f(\mathbf{x}_{t-1},\bm{\xi}_{t})\big)$ [...] $\mathbf{m}_{t}=\beta_{1}\mathbf{m}_{t-1}+(1-\beta_{1})\tilde{\mathbf{c}}_{t}$
```

## Remarks

- The framework covers first-order bases such as [[AdamW]] and [[Lion]] and second-order bases such as [[Shampoo]]: the paper calls its instances MARS-AdamW, MARS-Lion and MARS-Shampoo, and leaves the preconditioner $P_t$ to the base method. The properties above describe the framework, which is preconditioned and carries a moving-average momentum; the concrete values of the state and of the weight decay are those of the instance.
- The scaling parameter $\gamma_t$ controls the strength of the variance reduction: at $\gamma_t = 0$ the correction term drops out, so the estimator $c_t$ is the stochastic gradient itself, and in the first instance the algorithm reduces to [[AdamW]]; at $\gamma_t = 1$ the momentum is the STORM momentum of Cutkosky and Orabona (2019). The paper notes that in practice $\gamma_t$ is often set between $0$ and $1$ (Section 3.2.1).
- Each step needs the gradient twice, at the current and at the previous parameter but from the current batch. The paper proposes an approximation, MARS-approx, that takes the older gradient of the difference at the previous step's own batch $\zeta_{t-1}$ rather than at the current batch, and recommends it for practice (Remark 3.3).
- Under Assumptions B.1 to B.3 of the paper — bounded variance, $L$-smoothness, and the preconditioner bounded below — and with $\lVert x_t \rVert_2$ bounded by a constant $D$, the step sizes $\eta_t=(s+t)^{-1/3}$ with $s\ge\max(8L^3/\rho^3,64\lambda^3)$, the schedules $\beta_{1,t+1}=1-c_0\eta_t^2$ and $\beta_{2,t+1}=1-\eta_t^6$, and $T\ge s$, the paper proves for the variance-reduced [[AdamW]] of its Algorithm 2 the bound of its Theorem B.6, on the average squared error $\frac{1}{T}\sum_t \lVert \nabla \mathcal{L}(\theta_t) - u_t \rVert_2^2$ between the gradient of the objective and the momentum, which the paper summarises as a convergence rate of $O(\log T / T^{1/3})$ (Theorem B.6). The $O(T^{-1/3})$ rate the paper quotes in Section 3.1 and its comparison with the $O(T^{-1/4})$ rate it states is attainable by AdamW are the paper's own; the paper states the $O(T^{-1/4})$ rate for AdamW without a theorem or a citation for it.
- The source writes the parameters as `x_t`, the stochastic gradient as `∇f(x_t, ξ_t)`, the corrected estimator as `c_t`, the momentum as `m_t`, the scaling parameter as `γ_t`, and the preconditioner as `H_t`.
