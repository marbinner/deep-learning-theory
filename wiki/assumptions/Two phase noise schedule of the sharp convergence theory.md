---
type: assumption
summary: The reverse process uses the two-phase noise schedule of the source, which rises exponentially and then stays flat, with the constant of the flat phase of order the log of the number of steps over the number of steps.
axis: algorithm
source: "[[li2024sharp]]"
locator: "Section 3.1, Eq. (21)"
review: draft
---

The reverse process of the [[Probability flow ODE]] uses the noise schedule $\{\beta_t\}$ of the source, in two phases: for small $t$ (the data end of the chain) $\beta_t$ grows exponentially from $\beta_1 = 1 - \alpha_1 = T^{-c_0}$,

$$\beta_t = 1 - \alpha_t = \frac{c_1 \log T}{T} \min\Big\{\beta_1\Big(1 + \frac{c_1 \log T}{T}\Big)^t, 1\Big\},$$

and once it reaches the level $c_1 \log T / T$ it stays flat for the remaining steps, where $T$ is the number of steps and $c_0, c_1$ are large enough numerical constants. The sampler runs from $t = T$ down to $t = 1$, and the schedule is read in that direction, so the flat phase is the early steps of the reverse process and the exponential phase its late steps.

```quote
For some large enough numerical constants $c_{0},c_{1}>0$, we set [...] $\beta_{t}$ $=1-\alpha_{t}=\frac{c_{1}\log T}{T}\min\bigg\{\beta_{1}\Big(1+\frac{c_{1}\log T}{T}\Big)^{t},\,1\bigg\}$. [...] In words, our choice of $\{\beta_{t}\}$ undergoes two phases: at the beginning (when $t$ is small), $\beta_{t}$ exhibits exponential increase; once it reaches the level of $\frac{c_{1}\log T}{T}$, it stays flat for the remaining steps.
```

> [!notation]
> - $\beta_t$ — the noise level of the forward process at step $t$: $1 - \alpha_t$, the variance of the Gaussian added at that step in the chain of [[Denoising diffusion sampler (definition)]].
> - $\alpha_t$ — the signal retained by the forward process at step $t$: the coefficient of the previous state in its transition.
> - $T$ — the number of steps of the sampler, which is also the number of steps of the forward chain.
> - $c_0$, $c_1$ — the numerical constants of the schedule, large enough for the source's theory.

## Remarks

- The schedule fixes the $\alpha_t$ the sampler's update uses, so it is a condition on the algorithm; the source adopts it for its theory and says the two-phase choice shares similarity with the choice of prior diffusion model theory ([[li2024sharp]], Section 3.1).
- The source states the schedule in the forward direction of its index, $t$ from $1$ to $T$; this note reads it in the reverse direction, in which the sampler runs.
- The schedule is not the polynomial schedule of [[karras2022elucidating]]: the source of this note does not compare the two.