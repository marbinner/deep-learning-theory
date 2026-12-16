---
type: assumption
summary: "In the heteroskedastic spiked model the latent variables and spike coordinates are standard normal and the coordinate variance law has mean one, is bounded away from zero, and has finite second moment."
axis: data
source: "[[medina2026hidden]]"
locator: "Section 3 and Assumption E.1 (A1)-(A2)"
review: draft
---

In the [[Heteroskedastic spiked covariance model]], the latent variables $\nu_\mu$ and the spike coordinates $u_i^\star$ are independent standard normal, and the coordinate variance law $P_\gamma$ has mean one, is supported in $[a,\infty)$ for some $a>0$, and has finite second moment. The signal strength $\beta>0$ and the masking ratio $\rho\in(0,1)$ are held fixed.

```quote
We specialize the model of Sec. 2 to $P_{u}=P_{\lambda}=\mathcal{N}(0,1)$ and a fixed, mean-one variance law supported in $[a,\infty)$ for some $a>0$, with finite second moment. We fix $\beta>0$ and $\rho\in(0,1)$ as $n,d\to\infty$ with $n/d\to\alpha$. The precise hypotheses, including additional edge conditions for bounded-noise PCA failure, are collected in Assumption E.1.
```

> [!notation]
> - $\mu$ — index of a sample.
> - $\nu_\mu$ — the latent variable of sample $\mu$; the source writes `\lambda_{\mu}`.
> - $u$ — the spike direction; its coordinate $i$ is $u_i^\star$.
> - $\gamma$ — the noise variance of a coordinate; coordinate $i$ has variance $\gamma_i^\star$.
> - $a$ — the positive lower bound of the variance support.
> - $\beta$ — the signal strength.
> - $\rho$ — the masking ratio.
> - $\chi$ — the sample complexity $n/d$; the source writes `\alpha`.

## Remarks
