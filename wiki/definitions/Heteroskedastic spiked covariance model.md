---
type: definition
kind: object
aliases: [Heteroskedastic spiked model, Spiked model with coordinate-wise noise]
summary: "A rank-one latent signal observed in coordinates whose independent Gaussian noise has coordinate-specific variances drawn once and shared across samples."
axis: data
source: "[[medina2026hidden]]"
locator: "Section 2, Eq. (1)"
review: draft
---

The **heteroskedastic spiked covariance model** generates $n$ samples with $d$ coordinates as

$$x_{\mu j} = \sqrt{\frac{\beta}{d}}\,\nu_\mu u_j^\star + \sqrt{\gamma_j^\star}\,z_{\mu j}, \qquad \mu \in [n],\ j \in [d],$$

where $u^\star$ is a shared latent direction (the spike), $\nu_\mu$ is the latent variable of sample $\mu$, $\beta > 0$ is the signal strength, $\gamma_j^\star > 0$ is the noise variance of coordinate $j$, and $z_{\mu j}$ is standard normal noise. The variables $\nu_\mu$ and $u_j^\star$ are independent with centered distributions of unit second moment, the coordinate variances $\gamma_j^\star$ are drawn independently from a positive law $P_\gamma$ with mean one and finite second moment, and all random families are mutually independent. When $\gamma_j^\star = 1$ for every coordinate the model reduces to the usual spiked covariance model.

```quote
Our goal is to compare prediction objectives and masking protocols for a data distribution that enables sharp high-dimensional analysis. Inspired by insights into the advantage of masking from [9] and by work on unsupervised learning in high dimensions [31, 22, 37], we consider a data model that separates a shared informative feature in the form of a spike from coordinate-specific nuisance fluctuations. Concretely, we consider $n$ samples with $d$ coordinates generated as

$$x_{\mu i}=\sqrt{\frac{\beta}{d}}\,\lambda_{\mu}u_{i}^{\star}+\sqrt{\gamma_{i}^{\star}}\,z_{\mu i},\qquad\mu\in[n],\quad i\in[d].$$

(1)

Here $\bm{u}^{\star}$ is the shared latent direction (spike), $\lambda_{\mu}$ is the latent variable of sample $\mu$, and $\beta>0$ controls signal strength. The variance $\gamma_{i}^{\star}$ sets the strength of nuisance fluctuations in coordinate $i$: a large value increases input variance independently of the spiked direction. These variances are drawn once and shared by all samples, whereas the noise realizations $z_{\mu i}$ change across samples and coordinates.

The variables $\lambda_{\mu}$ and $u_{i}^{\star}$ are independently drawn from centered, unit-second-moment distributions $P_{\lambda}$ and $P_{u}$; $z_{\mu i}\mathrel{\overset{\mathrm{iid}}{\sim}}\mathcal{N}(0,1)$, and the variances $\gamma_{i}^{\star}\mathrel{\overset{\mathrm{iid}}{\sim}}P_{\gamma}$ are positive. We normalize $\mathbb{E}_{\gamma}[\gamma]=1$ and write $\kappa_{2}=\mathbb{E}_{\gamma}[\gamma^{2}]<\infty$; hence $\kappa_{2}\geq 1$, with equality only for homogeneous noise. All random families are mutually independent. The case $P_{\gamma}=\delta_{1}$ is the standard spiked covariance model [31].
```

> [!notation]
> - $\mu$ — index of a sample.
> - $\beta$ — the signal strength of the rank-one latent component.
> - $\nu_\mu$ — the latent variable of sample $\mu$; the source writes `\lambda_{\mu}`.
> - $u$ — the shared latent direction (spike); its coordinate $j$ is $u_j^\star$.
> - $\gamma$ — the noise variance of a coordinate; coordinate $j$ has variance $\gamma_j^\star$.
> - $z_{\mu j}$ — standard normal noise in coordinate $j$ of sample $\mu$.
> - $P$ — a probability law; $P_\gamma$ is the law of the coordinate noise variances, with mean one and finite second moment.
> - $\kappa_2$ — the second moment $\mathbb{E}_\gamma[\gamma^2]$ of the noise variance.

## Remarks
