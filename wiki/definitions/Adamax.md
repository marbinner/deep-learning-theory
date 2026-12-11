---
type: definition
kind: procedure
family: optimizer
summary: Adam with the denominator of the step taken coordinate by coordinate from the largest absolute gradient seen so far, each decayed by the second decay rate.
axis: algorithm
source: "[[kingma2015adam]]"
locator: "Section 7.1, Algorithm 2"
variant-of: "[[Adam]]"
order: first
adaptive: yes
momentum: moving-average
decoupled-weight-decay: no
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**Adamax** is [[Adam]] with its second moment replaced by the exponentially weighted infinity norm of the gradient: in each coordinate, the largest absolute gradient seen so far, each past one decayed by $\beta_2$, in place of the running average of the entrywise square of the gradient. With $g_t$ the stochastic gradient at step $t$ and $\mu_t$ the running average of the gradient as in [[Adam]], and a decay rate $\beta_2 \in [0, 1)$, it starts from $\mu_0 = u_0 = 0$ and iterates

$$\mu_t = \beta_1 \mu_{t-1} + (1 - \beta_1) \, g_t, \qquad u_t = \max(\beta_2 \, u_{t-1}, \, |g_t|) ,$$

$$\theta_t = \theta_{t-1} - \frac{\eta}{1 - \beta_1^t} \, \frac{\mu_t}{u_t} ,$$

where the maximum and the division act on each coordinate, $\eta > 0$ is the learning rate, $\beta_1 \in [0, 1)$ the decay rate of the gradient average and $\beta_1^t$ its $t$-th power, and the factor $\eta / (1 - \beta_1^t)$ is the learning rate with the bias correction of the first average. Only the first average is corrected for the bias of its start at zero; $u_t$ needs no correction, as the source notes. The magnitude of the parameter updates has a simpler bound with AdaMax than with Adam, namely at most $\eta$, the learning rate: $|\Delta_t| \leq \eta$, where $\Delta_t$ is the update $\theta_t - \theta_{t-1}$.

> [!notation]
> - $u_t$ — the exponentially weighted infinity norm of the gradient at step $t$, coordinate by coordinate: the largest absolute gradient seen so far, each decayed by $\beta_2$ at every later step.
> - $\Delta_t$ — the update of the parameters at step $t$: $\theta_t - \theta_{t-1}$.

```quote
In Adam, the update rule for individual weights is to scale their gradients inversely proportional to a (scaled) $L^{2}$ norm of their individual current and past gradients. We can generalize the $L^{2}$ norm based update rule to a $L^{p}$ norm based update rule. Such variants become numerically unstable for large $p$. However, in the special case where we let $p\to\infty$, a surprisingly simple and stable algorithm emerges; see algorithm 2. [...] Note that the decay term is here equivalently parameterised as $\beta_{2}^{p}$ instead of $\beta_{2}$. Now let $p\to\infty$, and define $u_{t}=\lim_{p\to\infty}(v_{t})^{1/p}$ [...] Which corresponds to the remarkably simple recursive formula: [...] with initial value $u_{0}=0$. Note that, conveniently enough, we don't need to correct for initialization bias in this case. Also note that the magnitude of parameter updates has a simpler bound with AdaMax than Adam, namely: $|\Delta_{t}|\leq\alpha$.
```

## Remarks

- The source writes the step size as `α`, the first moment as `m_t`, the exponentially weighted infinity norm as `u_t` and the second decay rate as `β_2`; this note writes $\eta$, $\mu_t$ and $\beta_2$, as in [[Adam]].
- AdaMax is the limit $p \to \infty$ of the family of Adam with the step in each coordinate scaled by the $p$-th root of an average of the $p$-th powers of the absolute gradients, taken with decay rate $\beta_2^p$; the source derives the recursion for $u_t$ from that limit (equations (6) to (11)).
- The source gives as good default settings for the machine learning problems it tested a learning rate of 0.002, $\beta_1 = 0.9$ and $\beta_2 = 0.999$; there is no constant in the denominator, as [[Adam]] has.
- The update takes two tensors of the size of the parameters, $\mu_t$ and $u_t$.
- The source's convergence analysis, in its Section 4, is for Adam's Algorithm 1 and not for this variant, and the experiments of its Section 6 do not run it.
