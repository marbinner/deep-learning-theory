---
type: assumption
summary: The noised state is a Gaussian interpolant between data and correlated noise with non-increasing alpha, non-decreasing sigma and alpha squared plus sigma squared equal to one.
axis: [data, architecture]
source: "[[pfrommer2026understanding]]"
locator: "Definition 2.1"
review: draft
---

Let $u_0$ be a continuous random variable supported on $\mathbb{R}^d$ with a density and finite second moment, and let $u_1\sim\mathcal{N}(0,\Gamma)$ be independent of $u_0$, where $\Gamma\in\mathbb{R}^{d\times d}$ is symmetric positive definite. For continuously differentiable functions $\alpha,\nu\colon[0,1]\to\mathbb{R}$, the interpolant at diffusion time $\tau\in[0,1]$ is $u_\tau=\alpha(\tau)u_0+\nu(\tau)u_1$, where the schedule satisfies $\alpha(0)=1$, $\nu(0)=0$, $\alpha(1)=0$, $\nu(1)=1$, $\alpha(\tau)^2+\nu(\tau)^2=1$ for all $\tau$, with $\alpha$ non-increasing and $\nu$ non-decreasing.

```quote
Let $X_{0}$ be a continuous random variable supported on $\mathbb{R}^{n}$ with density $p_{0}(x)$ and finite second moment, and let
$X_{1}\sim\mathcal{N}(0,\Sigma)$ be independent of $X_{0}$, where
$\Sigma\in\mathbb{R}^{n\times n}$ is symmetric positive definite. For continuously
differentiable functions $\alpha,\sigma\colon[0,1]\to\mathbb{R}$, define,

$$X_{t}:=\alpha(t)X_{0}+\sigma(t)X_{1},$$

(2.1)

where the noise schedule $(\alpha,\sigma)$ satisfies,

$$\alpha(0)=1,\quad\sigma(0)=0,\qquad\alpha(1)=0,\quad\sigma(1)=1,\qquad\alpha(t)^{2}+\sigma(t)^{2}=1,$$

(2.2)

with $\alpha$ non-increasing and $\sigma$ non-decreasing. For simplicity we only consider variance-preserving interpolants such that $\alpha(t)^{2}+\sigma(t)^{2}=1$ for all $t$.
```

> [!notation]
> - $u$ — the data-space variable: $u_0$ is the data point, $u_1$ the terminal noise, and $u_\tau$ the Gaussian interpolant at diffusion time $\tau$.
> - $\tau$ — the diffusion time, from the data at $0$ to the noise at $1$. The source writes `$t$`.
> - $\alpha(\tau)$ — the coefficient of the data in the interpolant.
> - $\nu(\tau)$ — the coefficient of the noise in the interpolant; the source writes `$\sigma(t)$`.
> - $\Gamma$ — the covariance of the terminal Gaussian noise; the source writes `$\Sigma$`.
