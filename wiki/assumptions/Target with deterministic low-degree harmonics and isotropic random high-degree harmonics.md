---
type: assumption
summary: Below a level s the spherical-harmonic coefficients of the target are deterministic, and at and above s they are zero-mean, isotropic and mutually uncorrelated.
axis: target
source: "[[xiao2022precise]]"
locator: "Section 4, Eqs. (10) and (11)"
review: draft
---

Let $s \ge 1$ be a fixed integer level, and let the target $f^\star$ on $\mathbb{S}^{d-1}$ be expanded in the orthonormal spherical harmonics as

$$f^\star(x) = \sum_{k \ge 1} \sum_{l=1}^{N_k} \hat f_{k,l} Y_{k,l}(x),$$

with $\hat f_k = (\hat f_{k,1}, \dots, \hat f_{k,N_k})^\top$ the vector of degree-$k$ coefficients. For every $k, k' \ge s$, the coefficients satisfy

$$\mathbb{E}\hat f_k = 0, \qquad \mathbb{E}\hat f_k \hat f_k^\top = \frac{F_k^2}{N_k} I_{N_k}, \qquad \mathbb{E}\hat f_k \hat f_{k'}^\top = 0,$$

so they are centred, isotropic within each degree and mutually uncorrelated across degrees. The coefficients of degree $k < s$ may be deterministic, and for those degrees $F_k^2 = \sum_{l=1}^{N_k} \hat f_{k,l}^2$. The sequence $F_k$ is fixed and satisfies

$$\sum_{k \ge 1} F_k^2 < \infty, \qquad F_{>j}^2 = \sum_{k>j} F_k^2 .$$

```quote
In this section, we establish the average generalization error for the kernel regression in the asymptotic regime $N(d,r)/m\to\alpha$, for some $\alpha\in(0,\infty)$ and $r\geq 1$ fixed. We assume the label function $f\in L^{2}(\mathbb{S}_{d-1})$ is given by

$\displaystyle f({\bm{x}})=\sum_{k\geq 1}\sum_{l\in[N(d,k)]}\hat{f}_{kl}Y_{kl}({\bm{x}})=\sum_{k\geq 1}\hat{\bm{f}}_{k}^{\top}Y_{k}({\bm{x}})\,,$

(10)

where $\hat{f}_{kl}$ are the “Fourier" coefficients and $\hat{\bm{f}}_{k}=[f_{kl}]_{l\in N(d,k)}^{\top}$. We need to make a technical assumption that for $k^{\prime},k\geq r$

$\displaystyle\mathbb{E}\hat{\bm{f}}_{k}=\bm{0},\,\quad\quad\mathbb{E}\hat{\bm{f}}_{k}\hat{\bm{f}}_{k}^{\top}=\frac{\hat{F}_{k}^{2}}{N(d,k)}{\bm{I}}_{N(d,k)}\quad\mathrm{and}\quad\mathbb{E}\hat{\bm{f}}_{k}\hat{\bm{f}}_{k^{\prime}}^{\top}={\bm{0}}_{N(d,k)\times N(d,k^{\prime})}$

(11)

i.e. $\hat{\bm{f}}_{k}$ is centered with isotropic covariance and $\{\hat{\bm{f}}_{k}\}_{k\geq r}$ are mutually uncorrelated.
Note that we allow $\hat{f}_{kl}$ to be deterministic for $k<r$.
We let ${\bm{F}}=(\hat{F}_{k})_{\geq 1}$ be a fixed sequence with
$\sum_{k\geq 1}\hat{F}_{k}^{2}<\infty$, where $\hat{F}_{k}^{2}=\sum_{l\in[N(d,k)]}\hat{f}_{kl}^{2}$ for $k<r$.
For convenience, set $\hat{F}_{>j}^{2}=\sum_{k>j}\hat{F}_{k}^{2}$ (similarly for $\hat{F}^{2}_{\geq j}$, $\hat{F}^{2}_{\leq j}$, etc.) and use ${\bm{f}}$ to denote the random vector $\{\hat{f}_{kl}\}_{kl}$.
```

> [!notation]
> - $s$ — the level at and above which the target's spherical-harmonic coefficients are random and isotropic; the source writes it `r`.
> - $Y_{k,l}$ — the $l$-th spherical harmonic of degree $k$ on the unit sphere.
> - $\hat f_{k,l}$ — the coefficient of degree-$k$ spherical harmonic $Y_{k,l}$ in the target; $\hat f_k$ is the column vector of degree-$k$ coefficients.
> - $N_k$ — the number of spherical harmonics of degree $k$ in dimension $d$; the source writes it `N(d,k)`.
> - $F_k$ — the constant fixing the variance $F_k^2/N_k$ of each degree-$k$ coefficient, and $F_{>j}$ is the tail constant with square $F_{>j}^2 = \sum_{k>j} F_k^2$; the source writes them with a hat, `\hat{F}_k`.

## Remarks

- The source states the condition for a fixed scaling degree, with the coefficients below it deterministic and those at and above it centred, isotropic and mutually uncorrelated; this note writes the level $s$, and a result sets $s$ equal to its scaling degree. The source's Appendix C also gives a stronger version with independent Gaussian coefficients.
- The condition only prescribes the first two moments across degrees; it does not require independence or Gaussianity of the spherical-harmonic coefficients, and it allows the low-degree part to be deterministic.
- The source writes the amplitude constants with a hat, `\hat{F}_k`, and the level as `r`; this note writes $F_k$ and $s$, because that letter is the polynomial scaling degree in the regime note and the hat is used for sample quantities in this wiki.
