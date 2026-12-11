---
type: result
summary: Adam's update is the sign of its momentum estimate multiplied coordinate by coordinate by a factor that is a function of the estimated relative variance of the gradient, so Adam is a variance-adapted sign descent.
rigor: heuristic
provenance: published
source: "[[balles2018dissecting]]"
locator: "Section 1.1 and Section 3.1"
assumes: ["[[Adam]]"]
about: ["[[Sign descent]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $\mu_t$ and $\nu_t$ be the bias-corrected running averages of the stochastic gradient and of its entrywise square that [[Adam]] keeps, and let the constant in its denominator be zero. The update direction of Adam can be rewritten, coordinate by coordinate, as

$$\frac{\mu_t}{\sqrt{\nu_t}} = \frac{\operatorname{sign}(\mu_t)}{\sqrt{\nu_t / \mu_t^2}} = \sqrt{\frac{1}{1 + \hat\eta_t^2}} \operatorname{sign}(\mu_t) , \qquad \hat\eta_t^2 := \frac{\nu_t - \mu_t^2}{\mu_t^2} ,$$

where the square root and the division act on each coordinate. The first factor is the sign of the momentum estimate; the second is a positive number at most one that shortens the step where the second moment is large compared with the first. If $\mu_t$ and $\nu_t$ estimate the first and second moments of the stochastic gradient, then $\nu_t - \mu_t^2$ estimates its variance and $\hat\eta_t^2$ the relative variance of the gradient. The source calls the second factor variance adaptation and reads Adam as sign descent with a per-coordinate variance-adapted step. When the stochastic gradient is Gaussian, the factor that minimizes the expected squared distance to the sign of the true gradient is $\operatorname{erf}\bigl(1/(\sqrt{2}\hat\eta_t)\bigr)$, which the factor $\sqrt{1/(1+\hat\eta_t^2)}$ closely approximates (Section 3.1 and Figure 3 of the source); the approximation is what makes the reading approximate rather than exact.

```quote
Ignoring $\varepsilon$ and assuming $|m_{t,i}|>0$ for the moment, we can rewrite the update direction as

$$\frac{m_{t}}{\sqrt{v_{t}}}=\frac{\sign(m_{t})}{\sqrt{\frac{v_{t}}{m_{t}^{2}}}}=\sqrt{\frac{1}{1+\frac{v_{t}-m_{t}^{2}}{m_{t}^{2}}}}\odot\sign(m_{t}),$$

(7)

where the sign is to be understood element-wise. Assuming that $m_{t}$ and $v_{t}$ approximate the first and second moment of the stochastic gradient—a notion that we will discuss further in §4.1—$(v_{t}-m_{t}^{2})$ can be seen as an estimate of the stochastic gradient variances. The use of the non-central second moment effectively cancels out the magnitude of $m_{t}$; it only appears in the ratio $(v_{t}-m_{t}^{2})/m_{t}^{2}$. Hence, adam can be interpreted as a combination of two aspects:

- •

The update direction for the $i$-th coordinate is given by the sign of $m_{t,i}$.

- •

The update magnitude for the $i$-th coordinate is solely determined by the global step size $\alpha$ and the factor

$$\gamma_{t,i}:=\sqrt{\frac{1}{1+\hat{\eta}_{t,i}^{2}}},$$

(8)

where $\hat{\eta}_{t,i}$ is an estimate of the relative variance,

$$\hat{\eta}^{2}_{t,i}:=\frac{v_{t,i}-m_{t,i}^{2}}{m_{t,i}^{2}}\approx\frac{\sigma^{2}_{t,i}}{\nabla\mathcal{L}_{t,i}^{2}}=:\eta^{2}_{t,i}.$$

(9)
```

> [!notation]
> - $\hat\eta_t$ — the estimate of the relative variance of the stochastic gradient at step $t$.
> - $\operatorname{sign}$ — the sign of a real number: one for a positive number, zero for zero and minus one for a negative number.
> - $\operatorname{erf}$ — the error function.

## Remarks

- The source writes the learning rate as `\alpha`, the momentum estimate as `m_t`, the second-moment estimate as `v_t` and the constant in the denominator as `\varepsilon`; this note writes $\eta$ for the learning rate, $\mu_t$ for `m_t` and $\nu_t$ for `v_t`. It quotes the source's update for the momentum, not for the raw stochastic gradient.
- The source's reading does not say that Adam is sign descent: the sign is taken of $\mu_t$, not of $g_t$, and the factor is one only when the relative variance vanishes. It says that the sign aspect and the variance adaptation can be separated, and its experiments find that, with the exception of its language-modelling problem, the sign aspect accounts for most of the difference between Adam and momentum SGD (Section 6.2).
- The bias correction of the two averages is part of [[Adam]]; the decomposition above uses the corrected $\mu_t$ and $\nu_t$. The factor is bounded by one and is not a step size: the learning rate is still $\eta$.
