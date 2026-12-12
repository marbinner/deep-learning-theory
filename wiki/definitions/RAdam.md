---
type: definition
kind: procedure
family: optimizer
summary: Adam with a rectification factor that rescales its adaptive step so that the step has consistent variance in every stage of training, with no warmup hyperparameter.
axis: algorithm
source: "[[liu2020variance]]"
locator: "Algorithm 2"
variant-of: "[[Adam]]"
order: first
adaptive: yes
momentum: moving-average
decoupled-weight-decay: no
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**RAdam** (Rectified Adam) is [[Adam]] with a factor $r_t$ that rescales its adaptive step so that the variance of the step is the same in every stage of training, a rectification the source derives without a warmup hyperparameter. With $g_t$ the stochastic gradient at step $t$, $\mu_t$ and $\nu_t$ the running averages of the gradient and of its entrywise square as in [[Adam]], and a decay rate $\beta_2 \in [0, 1)$, it starts from $\mu_0 = \nu_0 = 0$ and iterates

$$\rho_{\max} = \frac{2}{1 - \beta_2} - 1, \qquad \rho_t = \rho_{\max} - \frac{2 t \, \beta_2^t}{1 - \beta_2^t},$$

$$r_t = \sqrt{\frac{(\rho_t - 4)(\rho_t - 2)\, \rho_{\max}}{(\rho_{\max} - 4)(\rho_{\max} - 2)\, \rho_t}},$$

and then, once $\rho_t > 4$,

$$\theta_t = \theta_{t-1} - \eta \, r_t \, \frac{\hat\mu_t}{\sqrt{\hat\nu_t} + \xi} ,$$

and while $\rho_t \leq 4$, the plain momentum step

$$\theta_t = \theta_{t-1} - \eta \, \hat\mu_t ,$$

where $\hat\mu_t = \mu_t / (1 - \beta_1^t)$ and $\hat\nu_t = \nu_t / (1 - \beta_2^t)$ are the bias-corrected averages, $\eta > 0$ is the step size, $\xi > 0$ a small constant, and the square, the square root and the division act on each coordinate. The factor $r_t$ is built so that the variance of the rectified step is the variance of the Adam step at $\rho_t = \rho_{\max}$; the source derives it from approximating the variance of the square root of the second-moment estimate by a scaled inverse chi-square with $\rho_t$ degrees of freedom, whose variance is larger when fewer samples have entered the average. Until $\rho_t > 4$, that variance does not exist and RAdam takes the step of [[Stochastic gradient descent with momentum]] along the bias-corrected gradient instead; $\rho_t$ rises to $\rho_{\max}$, which is at most $4$ only when $\beta_2 \leq 0.6$, in which case the source notes RAdam degenerates to SGD with momentum and the whole run is the momentum step.

> [!notation]
> - $\rho_{\max}$ — the length of the simple moving average that the second-moment average approximates once many steps have been taken: its maximum.
> - $\rho_t$ — the estimated length of the simple moving average at step $t$, taken as the number of degrees of freedom of the approximating distribution.
> - $r_t$ — the rectification factor at step $t$: the factor that rescales the adaptive step so that its variance matches the value at $\rho_t = \rho_{\max}$.

```quote
Applying our rectification term to Adam, we come up with a new variant of Adam, Rectified Adam (RAdam), as summarized in Algorithm 2. Specifically, when the length of the approximated SMA is less or equal than 4, the variance of the adaptive learning rate is intractable and the adaptive learning rate is inactivated. Otherwise, we calculate the variance rectification term and update parameters with the adaptive learning rate. [...] if $\beta_{2}\leq 0.6$, we have $\rho_{\infty}\leq 4$ and RAdam is degenerated to SGD with momentum.
```

## Remarks

- The source writes the step size as `α`, the first moment as `m_t`, the second as `v_t` and the rectification term as `r_t`; this note writes $\eta$ and $\mu_t$, as in [[Adam]], and adds the bias correction of [[Adam]] explicitly, which the source's Algorithm 2 does too (line 7).
- Algorithm 2 has no constant in the denominator; the formula here keeps the $\xi$ of [[Adam]] so that the step is well defined as written, as in [[Adam]]. The source's experiments decouple weight decay, following the paper it cites for that; the property `decoupled-weight-decay` describes the algorithm as stated, which adds no decay of its own.
- The rectification factor has the same shape as linear warmup: the source notes that setting the factor to the ratio of $t$ to the warmup length, capped at that length, recovers the heuristic warmup, and that RAdam needs no such hyperparameter.
- The updates come from the derivation of Section 4.2 of the source: the variance of the adaptive learning rate under a scaled inverse chi-square approximation with $\rho_t$ degrees of freedom, approximated to first order, with the factor set to the square root of the ratio of that variance to its limit.
- The variance analysis assumes the gradients are zero-mean Gaussian and the second-moment estimate has that distribution; the source checks the approximation by simulation (Section 5.3), not by proof, and the reported improvements over Adam are empirical.
