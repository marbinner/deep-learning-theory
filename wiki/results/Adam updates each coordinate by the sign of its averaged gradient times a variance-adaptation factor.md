---
type: result
summary: The update direction of Adam factors, in every coordinate, into the sign of the averaged gradient times a factor set by the relative variance of that coordinate.
rigor: proved
kind: lemma
provenance: published
source: "[[balles2017dissecting]]"
locator: "Section 1.1, Eq. (7)"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Adam]]", "[[Sign descent (definition)]]"]
assumes: ["[[Adam]]"]
independent-of: [data, target, architecture, initialization, objective]
shows: ["[[Implicit bias]]"]
review: draft
---

[[balles2017dissecting]] show that the update of [[Adam]] is, in every coordinate, the product of the [[Sign descent (definition)|sign]] of its averaged gradient and a factor that depends only on the relative variance of the coordinate. Writing $\mu_t$ for the running average of the gradient and $\nu_t$ for the running average of its entrywise square, as in [[Adam]], and ignoring the constant $\xi$ in the denominator,

$$\frac{\mu_t}{\sqrt{\nu_t}} = \sqrt{\frac{1}{1 + \hat\eta_t^2}} \odot \operatorname{sign}(\mu_t), \qquad \hat\eta_t^2 := \frac{\nu_t - \mu_t^2}{\mu_t^2},$$

where $\hat\eta_t^2$ is the estimate of the relative variance $\sigma_t^2 / \nabla\mathcal{L}_t^2$ of each coordinate built from the two averages: the non-central second moment $\nu_t - \mu_t^2$ cancels the magnitude of $\mu_t$, so the magnitude of the update in coordinate $i$ is the global step size times a factor $\gamma_{t,i} = (1 + \hat\eta_{t,i}^2)^{-1/2}$ that shortens coordinates of high relative variance, and the direction of the update is the sign of $\mu_{t,i}$ alone.

```quote
Ignoring $\varepsilon$ and assuming $|m_{t,i}|>0$ for the moment, we can rewrite the update direction as [...] where the sign is to be understood element-wise. Assuming that $m_{t}$ and $v_{t}$ approximate the first and second moment of the stochastic gradient—a notion that we will discuss further in §4.1—$(v_{t}-m_{t}^{2})$ can be seen as an estimate of the stochastic gradient variances. [...] The variance adaptation factors shorten the update in directions of high relative variance, adapting for varying reliability of the stochastic gradient in different coordinates.
```

> [!notation]
> - $\hat\eta_t$ — the estimate of the relative standard deviation of the stochastic gradient in each coordinate, built from the two running averages of [[Adam]]; the source writes it `$\hat{\eta}$` and the variances `$\sigma_{t}^{2}$`.
> - $\gamma_t$ — the variance-adaptation factor of each coordinate; the source writes it `$\gamma$`.
> - $\varepsilon_i$ — the relative standard deviation of the stochastic gradient in coordinate $i$, the argument of the optimal factors below; the source writes it `$\eta_{i}$`, a letter this wiki gives to the learning rate.
> - $\rho_i$ — the probability that the sign of the stochastic gradient in coordinate $i$ equals the sign of the true gradient; the source writes it `$\rho_{i}$`.
> - $\operatorname{erf}$ — the error function, which the source writes as `$\operatorname{erf}$`.

## Proof

The source derives it in Section 1.1, Eq. (7), by dividing the numerator and the denominator of $\mu_t / \sqrt{\nu_t}$ by $\mu_t$; the identity is algebra, and the interpretation as an estimate of the relative variance needs the moving averages to approximate the first and second moments of the stochastic gradient, which the source calls Assumption 1 of its Section 4.1.

## Remarks

- The source writes the averages `m_t` and `v_t`, the relative standard deviation `\hat{\eta}` and the factor `\gamma`; this wiki writes $\mu_t$, $\nu_t$ as in [[Adam]] and declares $\hat\eta_t$ and $\gamma_t$ here.
- The factorization is an algebraic identity, not a claim that the factor is the best choice: [[balles2017dissecting]] show in their Lemma 1 that the factor minimizing the expected squared distance to the true update direction is $(1+\varepsilon_i^2)^{-1}$ for a stochastic gradient and $2\rho_i - 1$ for the sign of one, where $\rho_i$ is the probability that the sign of the stochastic gradient in coordinate $i$ has the correct sign; under a Gaussian assumption the optimal sign factor is $\operatorname{erf}[(\sqrt{2}\varepsilon_i)^{-1}]$, and the source notes that Adam's $(1+\varepsilon_i^2)^{-1/2}$ closely approximates that expression, so Adam is an approximate realization of the optimal scheme for the sign, with the caveat that it applies the factor to the sign of the averaged gradient rather than to the sign of a single stochastic gradient.
- The two aspects it separates are compared experimentally in the source: on its four problems the sign aspect dominates, and its usefulness is problem-dependent.