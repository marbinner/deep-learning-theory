---
type: result
summary: In random features regression, the limit of the expected width of the credible ball at the penalty that minimizes the risk equals the limit of the risk of the ridge predictor minus the noise variance.
rigor: proved
kind: theorem
provenance: published
source: "[[baek2023asymptotics]]"
locator: "Proposition 4"
assumes: ["[[Linear target plus a Gaussian process]]", "[[Random features with a Gaussian prior on the readout]]", "[[Inputs uniform on the sphere]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
quantity: ["[[Posterior predictive variance]]", "[[Out-of-sample prediction risk]]"]
models: ["[[Random features model]]"]
review: draft
---

Let the labels and the sizes be as in [[linear target plus a gaussian process]], let the readout carry the Gaussian prior of [[random features with a gaussian prior on the readout]] and let the inputs be [[inputs uniform on the sphere]], in the proportional regime of [[proportional asymptotics]]. Write $\mathcal{R}_{\mathrm{wide}}$ and $\mathcal{R}_{\mathrm{lsamp}}$ for the limits of the risk of the ridge predictor as the number of features, respectively the number of samples, grows much faster than the input dimension, $\tau$ for the noise and $\rho$ for the signal-to-noise ratio, and $\mathcal{W}$ for the limit of the expected posterior predictive variance. Then

- if $\rho < \rho_\star$, the penalty that minimizes $\mathcal{R}_{\mathrm{wide}}$ is positive and at it the limit of the risk equals the limit of $\mathcal{W}$ minus $\tau^2$;
- if $\rho > \rho_\star$, that penalty is $0$; and
- with the number of samples growing much faster than the input dimension the minimizing penalty is $0$, and the limit of $\mathcal{R}_{\mathrm{lsamp}}$ at $0$ equals the limit of $\mathcal{W}$ minus $\tau^2$.

> [!notation]
> - $\rho$ — the signal-to-noise ratio of the model: the square of the norm of the linear part of the target over the sum of the variance of its non-linear part and the variance of the label noise.
> - $\tau$ — the standard deviation of the label noise.
> - $\mathcal{R}_{\mathrm{wide}}$, $\mathcal{R}_{\mathrm{lsamp}}$ — the limits of the risk of the ridge predictor as one of the two sizes of the model goes to infinity.
> - $\mathcal{W}$ — the limit of the expected posterior predictive variance of the readout.
> - $\rho_\star$ — the threshold of the signal-to-noise ratio below which the penalty that minimizes the risk is positive: a function of the width ratio of the two limits, which the source writes `rho_{*}` and which is not given a symbol of its own here.

```quote
If $\rho<\rho_{*}$, then $\min_{\bar{\lambda}\geq 0}\mathcal{R}_{wide}(\rho,\zeta,\psi_{2},\bar{\lambda})$, is attained at some $\lambda^{opt}>0$: [...] Furthermore, $\mathcal{R}_{wide}(\rho,\zeta,\psi_{2},\lambda^{opt})=\lim_{\psi_{1}\to\infty}\mathcal{S}^{2}(\psi_{1},\psi_{2},\lambda^{opt})-\tau^{2}$.

If, on the other hand, $\rho>\rho_{*}$, then ${\arg\min}_{\bar{\lambda}\geq 0}\mathcal{R}_{wide}(\rho,\zeta,\psi_{2},\bar{\lambda})=0$. Furthermore, $\mathcal{R}_{wide}(\rho,\zeta,\psi_{2},0)<\lim_{\psi_{1}\to\infty}\mathcal{S}^{2}(\psi_{1},\psi_{2},0)-\tau^{2}$.

${\arg\min}_{\bar{\lambda}\geq 0}\mathcal{R}_{lsamp}(\zeta,\psi_{1},\bar{\lambda})=0$ and $\mathcal{R}_{lsamp}(\zeta,\psi_{1},0)=\lim_{\psi_{2}\to\infty}\mathcal{S}^{2}(\psi_{1},\psi_{2},0)-\tau^{2}$.
```

## Proof

The source states Proposition 4 in Section 3.2, as Proposition 5.2 of [[mei2022generalization]] with the noise term added, and proves it in Appendix A: it sets the limit of the risk equal to the limit of the posterior variance minus the noise, and shows by way of Proposition 13.1 of that paper that the resulting cubic in one scalar is met precisely at the penalty that minimizes the risk when $\rho < \rho_\star$, that it has no solution when $\rho > \rho_\star$, and that in the large sample regime the minimizing penalty is $0$.

## Remarks

- The two quantities differ by the noise variance, which the source accounts for by the fact that its posterior variance is computed from the training error and includes both the approximation error and the variance of the data, while its risk is computed from the approximation error alone.
- The statement is about two limits taken one after the other and not about a finite problem. It says that the posterior is calibrated at the optimal penalty in the limit, and not that a credible ball of a trained network has the right radius: [[credible ball can be much wider than the risk]] is the source's own report of the gap before the limits.
- The source writes the limit of the expected posterior predictive variance as `S^2`; this wiki uses $S$ for the training sample, so the symbol here is $\mathcal{W}$.