---
type: definition
kind: procedure
summary: An estimator of the local learning coefficient from the expected sample loss under a posterior localized at the minimum and tempered by the inverse logarithm of the sample size.
source: "[[lau2024local]]"
locator: "Definition 2"
review: draft
---

For a parameter $\theta^\star$, set $\beta = 1/\log n$ and let $\gamma > 0$ be a localization scale. The **local learning coefficient estimator** is

$$\hat\kappa(\theta^\star) := n\beta\left[\mathbb{E}_{\theta \mid \theta^\star, \beta, \gamma}\,\hat R(\theta) - \hat R(\theta^\star)\right],$$

where $\hat R$ is the empirical risk and the expectation is over the distribution on the parameters with density proportional to

$$\exp\left\{-n\beta\,\hat R(\theta) - \frac{\gamma}{2}\lVert\theta - \theta^\star\rVert^2\right\}.$$

The estimator uses the sample loss twice: once at the point $\theta^\star$ and once in the expectation around it. In the source, $\theta^\star$ is a local minimum of the population risk, and in applications it is replaced by the minimizer of the empirical risk.

```quote
Let ${w^{*}}$ be a local minimum of $L(w)$. Let ${\beta^{*}}=1/\log n$.
The associated local learning coefficient estimator is given by

$$\hat{\lambda}(w^{*})\coloneqq n{\beta^{*}}\left[\mathrm{E}_{w|{w^{*}},{\beta^{*}},\gamma}L_{n}(w)-L_{n}({w^{*}})\right].$$

(12)
```

> [!notation]
> - $\hat\kappa(\theta^\star)$ — the local learning coefficient estimator at $\theta^\star$.
> - $\beta$ — the inverse temperature of the localized posterior, $1/\log n$.
> - $\gamma$ — the scale of the Gaussian localization around $\theta^\star$.

## Remarks

- The source writes the estimator as `\hat{\lambda}(w^{*})`, the sample negative log likelihood as `L_{n}(w)`, the inverse temperature as `\beta^{*}` and the expectation as `\mathrm{E}_{w|w^{*},\beta^{*},\gamma}`; the localization scale is its `\gamma`.
- The estimator is derived from the asymptotic expansion of the local free energy, in which the coefficient multiplies $\log n$ ([[lau2024local]], Section 4 and Appendix B). The source leaves open the conditions on $\gamma$ under which the localized free energy has the coefficient of the neighbourhood as its logarithmic term (Appendix D).
- In practice the expectation is approximated by samples from stochastic-gradient Langevin dynamics, which the source uses for all of its experiments (Section 4.4, Eq. (13)).
