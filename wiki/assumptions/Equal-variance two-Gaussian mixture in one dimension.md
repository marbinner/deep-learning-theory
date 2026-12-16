---
type: assumption
summary: A one-dimensional mixture of two equally weighted unit-variance Gaussians centred at plus and minus one.
axis: data
source: "[[chidambaram2024what]]"
locator: "Section 4; Theorem 5"
review: draft
---

In one dimension a sign $z$ is uniform on $\{\pm1\}$ and $u\sim\mathcal{N}(z\mu,\varsigma_0^2)$; the source takes $\mu=1$ and $\varsigma_0=1$, giving the density $q(u)=\frac12\mathcal{N}(u;1,1)+\frac12\mathcal{N}(u;-1,1)$.

```quote
Given mean parameter $\mu$ and variance $\sigma_{0}^{2}$, consider the random variables

$\displaystyle z$
$\displaystyle\sim\mathsf{Uniform}(\{\pm 1\})$

$\displaystyle x$
$\displaystyle\sim\mathcal{N}(z\mu,\sigma_{0}^{2}).$

The random variable $x$ is distributed according to a mixture of two Gaussians. Let $p_{0}$ denote its density.

[...]

For convenience, we take $\mu=1$ and $\sigma_{0}=1$, but our analysis naturally extends to other choices for these parameters.
```

> [!notation]
> - $u$ — the one-dimensional data variable; the source writes `$x$`.
> - $q$ — the density of $u$.
> - $z$ — the component sign, uniform on $\{\pm1\}$.
> - $\mu$ — the separation parameter of the component means; the source sets it to $1$.
> - $\varsigma_0$ — the common component standard deviation; the source sets it to $1$. The source writes `$\sigma_0$`.
