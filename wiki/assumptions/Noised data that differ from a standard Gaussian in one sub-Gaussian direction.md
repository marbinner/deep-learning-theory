---
type: assumption
axis: data
summary: At the noise level considered, the density of the noised data with respect to a standard Gaussian depends on the input only through one direction, along which the data are sub-Gaussian.
source: "[[bardone2026theory]]"
locator: "Section 4.1, Proposition 4.3"
review: draft
---

At the diffusion time $\tau$ considered, the noised input has a density $\rho_\tau(v^\top x)$ with respect to the standard Gaussian on $\mathbb{R}^d$, for one unit direction $v$. The projection of the noised input on $v$ is a sub-Gaussian random variable.

```quote
Assume that $L_{t}(x\cdot v)$ is the likelihood ratio of a sub-Gaussian random variable, and $\sigma$ an activation function such that $F_{\sigma}$ satisfies assumption 4.1 and assumption 4.2.
```

> [!notation]
> - $v$ — the unit direction along which the noised data differ from a standard Gaussian.
> - $\tau$ — the diffusion time, which fixes the noise level.
> - $\rho_\tau$ — the density of the noised data with respect to the standard Gaussian, as a function of the projection on $v$.

## Remarks

- Data with one spike meet it: a direction of larger variance, or the cumulant spike of [[Mixed cumulant data with one covariance spike and one cumulant spike]] when the covariance spike is absent. With both spikes present there are two directions, and the condition fails.
