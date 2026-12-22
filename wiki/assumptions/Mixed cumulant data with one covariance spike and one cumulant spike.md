---
type: assumption
axis: data
summary: The inputs are Gaussian noise plus one Gaussian direction of increased variance and one non-Gaussian direction whose variance is one, so that the second direction is invisible in the covariance when the two latent variables are independent.
source: "[[bardone2026theory]]"
locator: "Section 3.2, Eq. (6)"
review: draft
---

There are two unit vectors $u, v \in \mathbb{R}^d$, the covariance spike and the cumulant spike. Each input is

$$x = \sqrt{\beta_u}\, a_u\, u + \sqrt{\beta_v}\, a_v\, v + z ,$$

where $a_u \sim \mathcal{N}(0, 1)$ and $a_v$, which is $+1$ or $-1$ with probability one half each, are the latent variables, $z \sim \mathcal{N}(0, I_d - \beta_v v v^\top)$ is noise, and $\beta_u \ge 0$ and $\beta_v \in [0, 1]$ are constants that do not grow with $d$. Along $u$ the input is Gaussian with variance larger than one. Along $v$ it has variance one and is not Gaussian. If the two latent variables are independent, $v$ can therefore only be found from statistics of order higher than two.

```quote
We draw samples $x$ from the mixed cumulant model (MCM) of Bardone and Goldt [2024]. The idea of the mixed cumulant model is to generate inputs that appear isotropically Gaussian in all directions except along the two vectors, or “spikes”, [...] projecting inputs along this cumulant spike yields a non-Gaussian distribution; by constraining the variance of this distribution to be equal to one, we ensure that the cumulant spike $v$ can only be discovered using higher-order statistics of the inputs, making it harder to detect.
```

> [!notation]
> - $u$ — the covariance spike: the unit direction along which the input has a variance larger than one.
> - $v$ — the cumulant spike: the unit direction along which the input has variance one and is not Gaussian.
> - $\beta_u$ — the signal strength of the covariance spike; $\beta_v$ is that of the cumulant spike.
> - $a_u$ — the Gaussian latent variable of the covariance spike; $a_v$ is that of the cumulant spike, a random sign.
> - $z$ — the Gaussian noise of the input.

## Remarks

- The two latent variables may be independent or correlated. A result says which, because the answer depends on it. If they are correlated, the covariance has a cross term in $u$ and $v$, so the cumulant spike shows in it after all ([[bardone2024sliding]], Section 4.2).
- The source writes the latent variables `λ` and `ν`. This note writes $a_u$ and $a_v$, because $\lambda$ is the strength of a penalty in this wiki.
- With $\beta_v = 0$ and $u$ the only direction, this is the [[Spiked covariance model (definition)|spiked covariance model]] with one spike.
