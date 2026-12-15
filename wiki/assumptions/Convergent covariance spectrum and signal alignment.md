---
type: assumption
summary: The empirical covariance spectrum together with the alignments of the signal vector converges in Wasserstein distance, fixing the signal norm and its normalized projection.
axis: [data, target]
source: "[[montanari2019generalization]]"
locator: "Assumption 2"
review: draft
---

Let $\Sigma_n$ have eigenvalues $\tau_1\ge\dots\ge\tau_p>0$ and orthonormal eigenvectors $v_1,\dots,v_p$, and let $\theta_{\star,n}\in\mathbb{R}^{p}$ be the signal vector. Define

$$\rho_p=\left(\theta_{\star,n}^{\top}\Sigma_n\theta_{\star,n}\right)^{1/2}, \qquad a_i=\frac{\sqrt{p\tau_i}\,\langle v_i,\theta_{\star,n}\rangle}{\rho_p}.$$

The empirical distribution of the $p$ pairs $(\tau_i,a_i)$ converges in Wasserstein-2 distance, as $p\to\infty$, to a probability distribution $\mu$ on $(0,\infty)\times\mathbb{R}$, and

$$\int a^2\,\mu(\mathrm{d}\tau,\mathrm{d}a)=1, \qquad \rho=\lim_{p\to\infty}\rho_p=\int\frac{a^2}{\tau}\,\mu(\mathrm{d}\tau,\mathrm{d}a).$$

```quote
Let $\rho_{n}\equiv\langle{\boldsymbol{\theta}}_{*,n},{\boldsymbol{\Sigma}}_{n}{\boldsymbol{\theta}}_{*,n}\rangle^{1/2}$ and $\bar{w}_{i}\equiv\sqrt{p\lambda_{i}}\langle{\boldsymbol{v}}_{i},{\boldsymbol{\theta}}_{*,n}\rangle/\rho_{n}$. Then the empirical distribution of $\{(\lambda_{i},\bar{w}_{i})\}_{1\leq i\leq n}$ converges in Wasserstein-$2$ distance to a probability distribution $\mu$ on $\mathbb{R}_{>0}\times\mathbb{R}$: $\displaystyle\frac{1}{p}\sum_{i=1}^{p}\delta_{(\lambda_{i},\bar{w}_{i})}\stackrel{{\scriptstyle W_{2}}}{{\Longrightarrow}}\mu\,.$ (1.10) In particular, $\int w^{2}\mu({\rm d}\lambda,{\rm d}w)=1$, and we have that $\rho\equiv\lim_{n\to\infty}\rho_{n}=\int(w^{2}/\lambda)\mu({\rm d}\lambda,{\rm d}w).$ (1.11)
```

> [!notation]
> - $\tau$ — an eigenvalue coordinate of the limiting measure, with $\tau_i$ the $i$-th eigenvalue of $\Sigma_n$.
> - $v_i$ — the unit eigenvector of $\Sigma_n$ for $\tau_i$.
> - $\rho_p$ — the signal norm in the metric of $\Sigma_n$, $\rho_p^2=\theta_{\star,n}^{\top}\Sigma_n\theta_{\star,n}$; the same symbol without subscript is its limit.
> - $a$ — the second coordinate of the limiting measure, with $a_i$ the normalized alignment of the signal with the $i$-th eigenvector.
> - $\mu$ — the limiting probability distribution of $(\tau,a)$ on $(0,\infty)\times\mathbb{R}$.

## Remarks

- The source writes the covariance eigenvalues as `\lambda_i`, the alignments as `\bar{w}_{i}`, and the number of samples as `n`; this note writes them $\tau_i$, $a_i$, and the feature dimension as $p$, matching the sequence index $p$.
- The source states that the condition $\int a^2/\tau\,\mu(\mathrm{d}\tau,\mathrm{d}a)=1/\rho^2$ implies that $\theta_{\star,n}$ has norm tending to one; it notes that this normalization loses no generality.
- The empirical convergence is stated along a sequence; the source notes that it holds along subsequences under a tightness condition (Remark 1.1).
