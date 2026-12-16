---
type: definition
kind: quantity
summary: A one-parameter family of f-divergences that interpolates the empirical-likelihood, Kullback-Leibler and chi-squared divergences.
source: "[[duchi2021learning]]"
locator: "Section 2, Equation (6)"
review: draft
---

Let $\kappa\in(-\infty,\infty)\setminus\{0,1\}$ and let $\kappa_\star=\kappa/(\kappa-1)$. The **Cressie-Read divergence** from a probability distribution $Q$ to a probability distribution $P$ is the [[f-divergence]] with convex function

$$g_\kappa(u)=\frac{u^\kappa-\kappa u+\kappa-1}{\kappa(\kappa-1)},\qquad u\ge 0,$$

with $g_\kappa(u)=+\infty$ for $u<0$, and with $g_0$ and $g_1$ defined as the limits as $\kappa\to0$ and $\kappa\to1$. Explicitly, $D_{g_\kappa}(Q\Vert P)=\mathbb{E}_{P}[g_\kappa(\mathrm{d}Q/\mathrm{d}P)]$ when $Q\ll P$. At $\kappa=2$ the divergence is half the [[Chi-squared divergence|chi-squared divergence]] of this wiki, at $\kappa=1$ it is the [[Kullback-Leibler divergence|Kullback-Leibler divergence]], and at $\kappa=0$ it is the empirical-likelihood divergence.

```quote
For analytical reasons, we use the equivalent
Cressie-Read family of $f$-divergences [29]. These are
parameterized by $k\in(-\infty,\infty)\setminus\{0,1\}$,
$k_{*}=\frac{k}{k-1}$, with

$$f_{k}(t):=\frac{t^{k}-kt+k-1}{k(k-1)}~~~\mbox{so}~~~f_{k}^{*}(s):=\frac{1}{k}\left[\left({(k-1)s+1}\right)_{+}^{k_{*}}-1\right].$$

(6)

We let $f_{k}(t)=+\infty$ for $t<0$, and we
define $f_{1}$ and $f_{0}$ as their respective limits as $k\to 0,1$. The
family of divergences (6) includes $\chi^{2}$-divergence
($k=2$), empirical likelihood $f_{0}(t)=-\log t+t-1$, and KL-divergence
$f_{1}(t)=t\log t-t+1$, and we frequently use the shorthand
```

> [!notation]
> - $P$ — a probability distribution on the data space.
> - $Q$ — a probability distribution on the data space.
> - $\kappa$ — the parameter of the Cressie-Read family, a real number other than $0$ and $1$; the source writes it `k`.
> - $\kappa_\star$ — the conjugate exponent $\kappa/(\kappa-1)$.
> - $u$ — the argument of the convex function, a density ratio; the source writes it `t`.
> - $g_\kappa$ — the convex function defining the Cressie-Read divergence parameterized by $\kappa$.
> - $D_{g_\kappa}(Q\Vert P)$ — the Cressie-Read divergence from $Q$ to $P$.

## Remarks

- The source writes the parameter as `k`, the convex function as `f_k`, and the argument of the function as `t`; this note writes $\kappa$, $g_\kappa$ and $u$, because $k$ is an index, $f$ is the model function and $t$ is training time throughout the wiki. It writes the divergence as `D_{f_k}(Q|\!|P)` in the statement of its results; this note writes $D_{g_\kappa}(Q\Vert P)$.
- The source defines its chi-squared divergence with a factor $1/2$; thus its $\kappa=2$ case is $\frac12$ times the [[Chi-squared divergence|chi-squared divergence]] of this wiki. This note states the normalization rather than repeating the source's name without the factor.
- The conjugate in Equation (6) of the source is used to write its dual representation of the DRO problem; the tail-risk form is stated in [[Cressie-Read robust risk is a tail-norm penalty above a threshold]].
