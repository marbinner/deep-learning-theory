---
type: assumption
summary: For a fixed condition, the conditional distribution is a Gaussian mixture with one shared covariance and equal Mahalanobis radius of means, and the unconditional is a single Gaussian with that center and covariance.
axis: data
source: "[[pfrommer2026understanding]]"
locator: "Definitions 3.1 and 3.2"
review: draft
---

For a fixed conditioning value $c$, the conditional density has the common-radius Gaussian mixture form
$$q(u\mid c) = \sum_{k=1}^M \rho_k \mathcal{N}(u; \mu_k, \Gamma), \qquad \rho_k > 0, \quad \sum_{k=1}^M \rho_k = 1,$$
with $\Gamma \succ 0$, and there is a center $\bar\mu\in\mathbb{R}^d$ and radius $r\ge 0$ such that $\lVert\mu_k-\bar\mu\rVert_{\Gamma^{-1}}=r$ for every $k$. The unconditional density is the single Gaussian $\mathcal{N}(u;\bar\mu,\Gamma)$.

```quote
A common-radius Gaussian mixture is a random variable $X$ with density $q(x)$ such that

$$q(x)=\sum_{k=1}^{K}\pi_{k}\mathcal{N}(x;\mu_{k},\Sigma),\qquad\pi_{k}>0,\qquad\sum_{k=1}^{K}\pi_{k}=1,$$

(3.1)

where $\Sigma\succ 0$ and there exists some center $\bar{\mu}\in\mathbb{R}^{n}$ and $R\geq 0$ such that
$\|\mu_{k}-\bar{\mu}\|_{\Sigma^{-1}}=R$ for every $k$.
We say that a conditional distribution $q(x|c)$ satisfies (3.1) at $c$ if $q(\cdot|c)$ matches the above density.

[...]

We say that for a fixed $C=c$, the densities $p_{0}(x|c)$ and $p_{0}(x)$ in $X$ satisfy a common-radius conditioning property if, as a function of $x$, $p_{0}(x|c)$ has the form of Equation (3.1) for some $\mu_{1},\ldots,\mu_{k},\bar{\mu},$ and $\Sigma$ and $p_{0}(x)=\mathcal{N}(x;\bar{\mu},\Sigma)$.
```

> [!notation]
> - $u$ — a data point in $\mathbb{R}^d$.
> - $q$ — a density on the data space: the conditional, unconditional, or noised distribution that the formula names.
> - $c$ — a conditioning value.
> - $M$ — the number of Gaussian components in the conditional mixture.
> - $\rho_k$ — the weight of component $k$; the source writes `$\pi_k$`.
> - $\mu_k$ — the mean of component $k$; $\bar\mu$ is the center of the common-radius arrangement and the mean of the unconditional Gaussian.
> - $\Gamma$ — the shared covariance matrix of the mixture components and of the unconditional Gaussian; the source writes `$\Sigma$`.
> - $r$ — the common Mahalanobis radius of the component means; the source writes `$R$`.
