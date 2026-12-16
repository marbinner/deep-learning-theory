---
type: assumption
summary: "Each input has a rank-one shared latent direction plus independent coordinate noise whose variance varies across coordinates and is drawn once and shared by all samples."
axis: data
source: "[[medinamoreira2026hidden]]"
locator: "Section 2, Eq. (1)"
review: draft
---

For $n$ samples in $d$ coordinates, the input coordinates are

$$x_{ij}=\sqrt{\frac{\beta}{d}}\,z_i u_j^\star+\sqrt{\nu_j^\star}\,\xi_{ij}, \qquad i\in[n],\quad j\in[d].$$

Here $u^\star\in\mathbb R^d$ is the shared latent direction (the spike), $z_i$ is the latent variable of sample $i$, and $\beta>0$ is the signal strength. The positive variance $\nu_j^\star$ of coordinate $j$ sets the strength of nuisance fluctuations there; the variances are drawn once and shared by all samples, while the noise realizations $\xi_{ij}$ vary across samples and coordinates. The latent coefficients $z_i$ and coordinates $u_j^\star$ are independent draws from centered distributions with unit second moment; the noise is independent standard normal, $\xi_{ij}\sim\mathcal{N}(0,1)$; the variances are independent draws from a positive distribution with mean $\mathbb{E}[\nu_j^\star]=1$ and finite second moment $\kappa_2=\mathbb{E}[(\nu_j^\star)^2]$. All these families are independent of one another. When every variance equals one, this is the standard spiked covariance model.

```quote
Concretely, we consider $n$ samples with $d$ coordinates generated as $$x_{\mu i}=\sqrt{\frac{\beta}{d}}\,\lambda_{\mu}u_{i}^{\star}+\sqrt{\gamma_{i}^{\star}}\,z_{\mu i},\qquad\mu\in[n],\quad i\in[d].$$ (1) Here $\bm{u}^{\star}$ is the shared latent direction (spike), $\lambda_{\mu}$ is the latent variable of sample $\mu$, and $\beta>0$ controls signal strength. The variance $\gamma_{i}^{\star}$ sets the strength of nuisance fluctuations in coordinate $i$: a large value increases input variance independently of the spiked direction. These variances are drawn once and shared by all samples, whereas the noise realizations $z_{\mu i}$ change across samples and coordinates. The variables $\lambda_{\mu}$ and $u_{i}^{\star}$ are independently drawn from centered, unit-second-moment distributions $P_{\lambda}$ and $P_{u}$; $z_{\mu i}\mathrel{\overset{\mathrm{iid}}{\sim}}\mathcal{N}(0,1)$, and the variances $\gamma_{i}^{\star}\mathrel{\overset{\mathrm{iid}}{\sim}}P_{\gamma}$ are positive. We normalize $\mathbb{E}_{\gamma}[\gamma]=1$ and write $\kappa_{2}=\mathbb{E}_{\gamma}[\gamma^{2}]<\infty$; hence $\kappa_{2}\geq 1$, with equality only for homogeneous noise. All random families are mutually independent. The case $P_{\gamma}=\delta_{1}$ is the standard spiked covariance model [31].
```

> [!notation]
> - $z_i$ — the latent variable of sample $i$.
> - $u_j^\star$ — coordinate $j$ of the shared latent direction $u^\star$.
> - $\beta$ — the signal strength.
> - $\nu_j^\star$ — the nuisance variance of coordinate $j$.
> - $\xi_{ij}$ — the standard normal noise in coordinate $j$ of sample $i$.
> - $\kappa_2$ — the second moment of a coordinate variance.

## Remarks

- The source writes latent variables as `\lambda_\mu` and noise variances as `\gamma_i^\star`; here $z_i$ is the latent coefficient and $\nu_j^\star$ the variance, so $\lambda$ remains the wiki's penalty strength and the source's `\gamma` is not used for the aspect ratio of [[Proportional asymptotics]].
- The standard [[Spiked covariance model]] has homogeneous noise, $\nu_j^\star=1$ for every $j$. The heteroscedastic model reduces to it in that case; the paper shows the two objectives behave differently once the variances vary across coordinates.
